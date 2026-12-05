pub(crate) mod decode;
pub(crate) mod mixer;
pub(crate) mod output;

pub(crate) use decode::{decode_audio_bytes, DecodedClip};
pub(crate) use output::shared_audio_engine;
#[cfg(test)]
pub(crate) use output::AudioEngine;

#[cfg(test)]
pub(crate) mod tests {
    use super::{decode_audio_bytes, AudioEngine};

    pub(crate) fn make_test_wav_pcm16_mono(sample_rate: u32, samples: &[i16]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let riff_len = 36 + data_len;
        let byte_rate = sample_rate * 2;
        let mut out = Vec::with_capacity(44 + data_len as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&riff_len.to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for &s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn wav_decode_and_mixer_panning_rate_loop_and_completion_match_aosp() {
        // cite: frameworks-base SoundPool.java#play, setVolume, setLoop, setRate
        // cite: frameworks-base MediaPlayer.java#start, seekTo, getDuration, isPlaying
        let pcm: Vec<i16> = (0..480).map(|_| 16384i16).collect();
        let wav = make_test_wav_pcm16_mono(48_000, &pcm);
        let clip = decode_audio_bytes(&wav, Some("wav")).expect("wav clip should decode");
        assert_eq!(clip.sample_rate, 48_000);
        assert_eq!(clip.channels, 1);
        assert_eq!(clip.frame_count(), 480);
        assert_eq!(clip.duration_ms(), 10);

        let engine = AudioEngine::new_null(48_000);
        let voice = engine.spawn_clip(clip.clone(), 0.25, 0.75, 0, 2.0, true, false);
        assert!(engine.is_playing(voice));

        let first = engine.render_stereo_frames(120);
        assert!((first[0] - 0.125).abs() < 0.02);
        assert!((first[1] - 0.375).abs() < 0.02);
        assert!(engine.is_playing(voice));

        let rest = engine.render_stereo_frames(200);
        assert!(rest[0].abs() > 0.05);
        assert!(!engine.is_playing(voice));
        assert!(engine.take_completed(voice));
        assert!(!engine.take_completed(voice));

        let looping = engine.spawn_clip(clip, 1.0, 1.0, -1, 1.0, true, false);
        let loop_out = engine.render_stereo_frames(1200);
        assert!(loop_out.iter().all(|&s| s > 0.4));
        assert!(engine.is_playing(looping));
        engine.seek_ms(looping, 5);
        assert!((engine.position_ms(looping) as i32 - 5).abs() <= 1);
        engine.remove_voice(looping);
        assert!(!engine.is_playing(looping));
    }

    #[test]
    fn pcm_ring_resamples_audiotrack_writes_and_flushes() {
        // cite: frameworks-base AudioTrack.java#write, play, flush
        let engine = AudioEngine::new_null(48_000);
        let voice = engine.spawn_pcm_stream(24_000, 1);
        let samples = vec![16384i16; 240];
        engine.push_pcm_i16(voice, &samples);
        engine.set_playing(voice, true);

        let out = engine.render_stereo_frames(200);
        assert!((out[0] - 0.5).abs() < 0.05);
        assert!((out[1] - 0.5).abs() < 0.05);

        engine.flush_pcm(voice);
        let silent = engine.render_stereo_frames(32);
        assert!(silent.iter().all(|&s| s == 0.0));
    }
}
