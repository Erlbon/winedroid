use std::sync::Arc;

#[derive(Debug, Clone)]
pub(crate) struct DecodedClip {
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) samples: Arc<[f32]>,
}

impl DecodedClip {
    pub(crate) fn from_pcm(sample_rate: u32, channels: u16, samples: Vec<f32>) -> Self {
        Self {
            sample_rate: sample_rate.max(1),
            channels: channels.clamp(1, 2),
            samples: Arc::from(samples),
        }
    }

    pub(crate) fn frame_count(&self) -> usize {
        self.samples.len() / usize::from(self.channels.max(1))
    }

    pub(crate) fn duration_ms(&self) -> u32 {
        let frames = self.frame_count() as u64;
        let rate = u64::from(self.sample_rate.max(1));
        ((frames.saturating_mul(1000)) / rate).min(u64::from(u32::MAX)) as u32
    }
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
pub(crate) fn decode_audio_bytes(bytes: &[u8], hint_ext: Option<&str>) -> Option<DecodedClip> {
    use std::io::Cursor;
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
    use symphonia::core::errors::Error;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    if bytes.is_empty() {
        return None;
    }

    let cursor = Cursor::new(bytes.to_vec());
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = hint_ext {
        let clean = ext.trim_start_matches('.');
        if !clean.is_empty() {
            hint.with_extension(clean);
        }
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)?;
    let track_id = track.id;
    let mut sample_rate = track.codec_params.sample_rate.unwrap_or(44_100);
    let mut src_channels = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .ok()?;

    let mut out_samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(_)) => break,
            Err(Error::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        };
        let spec = *decoded.spec();
        sample_rate = spec.rate.max(1);
        src_channels = spec.channels.count().max(1);

        let capacity = decoded.capacity() as u64;
        let need_new_buf = sample_buf
            .as_ref()
            .map(|buf| buf.capacity() < decoded.frames() * src_channels)
            .unwrap_or(true);
        if need_new_buf {
            sample_buf = Some(SampleBuffer::<f32>::new(capacity, spec));
        }
        let Some(buf) = sample_buf.as_mut() else {
            continue;
        };
        buf.copy_interleaved_ref(decoded);
        let slice = buf.samples();

        if src_channels <= 2 {
            out_samples.extend_from_slice(slice);
        } else {
            for frame in slice.chunks_exact(src_channels) {
                out_samples.push(frame[0]);
                out_samples.push(frame[1]);
            }
        }
    }

    if out_samples.is_empty() {
        return None;
    }
    let out_channels = if src_channels == 1 { 1 } else { 2 };
    Some(DecodedClip::from_pcm(
        sample_rate,
        out_channels,
        out_samples,
    ))
}

#[cfg(not(all(feature = "audio", not(target_family = "wasm"))))]
pub(crate) fn decode_audio_bytes(_bytes: &[u8], _hint_ext: Option<&str>) -> Option<DecodedClip> {
    None
}
