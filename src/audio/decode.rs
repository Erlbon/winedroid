use std::fmt;
use std::io::Cursor;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub(crate) struct SharedByteSlice {
    bytes: Arc<[u8]>,
    start: usize,
    end: usize,
}

impl SharedByteSlice {
    pub(crate) fn from_arc(bytes: Arc<[u8]>, offset: i64, length: i64) -> Self {
        let start = offset.max(0) as usize;
        if start >= bytes.len() {
            return Self {
                bytes,
                start: 0,
                end: 0,
            };
        }
        let end = if length < 0 {
            bytes.len()
        } else {
            start.saturating_add(length as usize).min(bytes.len())
        };
        Self { bytes, start, end }
    }

    pub(crate) fn from_vec(bytes: Vec<u8>) -> Self {
        let len = bytes.len();
        Self {
            bytes: Arc::from(bytes),
            start: 0,
            end: len,
        }
    }

    #[inline]
    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.bytes[self.start..self.end]
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.start >= self.end
    }
}

impl AsRef<[u8]> for SharedByteSlice {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

#[derive(Debug, Clone)]
pub(crate) enum AudioDecodeError {
    EmptyInput,
    UnsupportedFormat(String),
    NoAudioTrack,
    DecoderInit(String),
    NoDecodedSamples,
    #[allow(dead_code)]
    AudioFeatureDisabled,
}

impl fmt::Display for AudioDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "empty audio data"),
            Self::UnsupportedFormat(err) => write!(f, "unsupported audio format: {err}"),
            Self::NoAudioTrack => write!(f, "no decodable audio track found"),
            Self::DecoderInit(err) => write!(f, "audio decoder init failed: {err}"),
            Self::NoDecodedSamples => write!(f, "no PCM samples decoded"),
            Self::AudioFeatureDisabled => write!(f, "audio feature disabled at compile time"),
        }
    }
}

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

#[derive(Debug, Clone)]
pub(crate) struct ProbedAudioStream {
    pub(crate) source: SharedByteSlice,
    pub(crate) hint_ext: Option<String>,
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) duration_ms: u32,
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
pub(crate) struct OpenedStreamDecoder {
    pub(crate) format: Box<dyn symphonia::core::formats::FormatReader>,
    pub(crate) decoder: Box<dyn symphonia::core::codecs::Decoder>,
    pub(crate) track_id: u32,
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) duration_ms: u32,
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
pub(crate) fn open_stream_decoder(
    source: SharedByteSlice,
    hint_ext: Option<&str>,
) -> Result<OpenedStreamDecoder, AudioDecodeError> {
    use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    if source.is_empty() {
        return Err(AudioDecodeError::EmptyInput);
    }

    let cursor = Cursor::new(source);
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
        .map_err(|err| AudioDecodeError::UnsupportedFormat(err.to_string()))?;
    let format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(AudioDecodeError::NoAudioTrack)?;
    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.unwrap_or(44_100).max(1);
    let src_channels = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);
    let out_channels = if src_channels == 1 { 1 } else { 2 };
    let duration_ms = track
        .codec_params
        .n_frames
        .map(|frames| {
            ((frames.saturating_mul(1000)) / u64::from(sample_rate)).min(u64::from(u32::MAX)) as u32
        })
        .unwrap_or(0);
    let decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|err| AudioDecodeError::DecoderInit(err.to_string()))?;

    Ok(OpenedStreamDecoder {
        format,
        decoder,
        track_id,
        sample_rate,
        channels: out_channels,
        duration_ms,
    })
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
pub(crate) fn probe_audio_stream(
    source: SharedByteSlice,
    hint_ext: Option<&str>,
) -> Result<ProbedAudioStream, AudioDecodeError> {
    let opened = open_stream_decoder(source.clone(), hint_ext)?;
    Ok(ProbedAudioStream {
        source,
        hint_ext: hint_ext.map(str::to_owned),
        sample_rate: opened.sample_rate,
        channels: opened.channels,
        duration_ms: opened.duration_ms,
    })
}

#[cfg(not(all(feature = "audio", not(target_family = "wasm"))))]
pub(crate) fn probe_audio_stream(
    _source: SharedByteSlice,
    _hint_ext: Option<&str>,
) -> Result<ProbedAudioStream, AudioDecodeError> {
    Err(AudioDecodeError::AudioFeatureDisabled)
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
pub(crate) fn decode_audio_slice(
    source: SharedByteSlice,
    hint_ext: Option<&str>,
) -> Result<DecodedClip, AudioDecodeError> {
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::errors::Error;

    let mut opened = open_stream_decoder(source, hint_ext)?;
    let mut sample_rate = opened.sample_rate;
    let mut src_channels = usize::from(opened.channels);
    let mut out_samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match opened.format.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(_)) => break,
            Err(Error::ResetRequired) => {
                opened.decoder.reset();
                continue;
            }
            Err(_) => break,
        };
        if packet.track_id() != opened.track_id {
            continue;
        }
        let decoded = match opened.decoder.decode(&packet) {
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
        append_downmixed_samples(buf.samples(), src_channels, &mut out_samples);
    }

    if out_samples.is_empty() {
        return Err(AudioDecodeError::NoDecodedSamples);
    }
    let out_channels = if src_channels == 1 { 1 } else { 2 };
    Ok(DecodedClip::from_pcm(
        sample_rate,
        out_channels,
        out_samples,
    ))
}

#[cfg(not(all(feature = "audio", not(target_family = "wasm"))))]
pub(crate) fn decode_audio_slice(
    _source: SharedByteSlice,
    _hint_ext: Option<&str>,
) -> Result<DecodedClip, AudioDecodeError> {
    Err(AudioDecodeError::AudioFeatureDisabled)
}

#[cfg(test)]
pub(crate) fn decode_audio_bytes(
    bytes: &[u8],
    hint_ext: Option<&str>,
) -> Result<DecodedClip, AudioDecodeError> {
    decode_audio_slice(SharedByteSlice::from_vec(bytes.to_vec()), hint_ext)
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
pub(crate) fn append_downmixed_samples(slice: &[f32], src_channels: usize, out: &mut Vec<f32>) {
    if src_channels <= 2 {
        out.extend_from_slice(slice);
    } else {
        for frame in slice.chunks_exact(src_channels) {
            out.push(frame[0]);
            out.push(frame[1]);
        }
    }
}
