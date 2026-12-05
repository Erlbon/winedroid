use std::sync::{Arc, Mutex, OnceLock};

use super::decode::DecodedClip;
use super::mixer::AudioMixer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AudioBackendKind {
    Auto,
    Cpal,
    Null,
}

impl AudioBackendKind {
    pub(crate) fn from_env() -> Self {
        match std::env::var("WINEDROID_AUDIO_BACKEND")
            .ok()
            .as_deref()
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("null" | "none" | "silent" | "off") => return Self::Null,
            Some("cpal" | "host") => return Self::Cpal,
            _ => {}
        }
        if cfg!(test) {
            return Self::Null;
        }
        if let Ok(v) = std::env::var("WINEDROID_HEADLESS") {
            if v == "1" || v.eq_ignore_ascii_case("true") {
                return Self::Null;
            }
        }
        Self::Auto
    }
}

pub(crate) struct AudioEngine {
    kind: AudioBackendKind,
    mixer: Arc<Mutex<AudioMixer>>,
    output_init: OnceLock<()>,
}

static SHARED_AUDIO_ENGINE: OnceLock<AudioEngine> = OnceLock::new();

pub(crate) fn shared_audio_engine() -> &'static AudioEngine {
    SHARED_AUDIO_ENGINE.get_or_init(|| AudioEngine::new(AudioBackendKind::from_env(), 48_000))
}

impl AudioEngine {
    pub(crate) fn new(kind: AudioBackendKind, sample_rate: u32) -> Self {
        Self {
            kind,
            mixer: Arc::new(Mutex::new(AudioMixer::new(sample_rate))),
            output_init: OnceLock::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn new_null(sample_rate: u32) -> Self {
        Self::new(AudioBackendKind::Null, sample_rate)
    }

    #[cfg(test)]
    pub(crate) fn render_stereo_frames(&self, frame_count: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; frame_count * 2];
        if let Ok(mut mixer) = self.mixer.lock() {
            mixer.mix_interleaved_f32(&mut out, 2);
        }
        out
    }

    fn ensure_output_started(&self) {
        if self.kind == AudioBackendKind::Null {
            return;
        }
        self.output_init.get_or_init(|| {
            #[cfg(all(feature = "audio", not(target_family = "wasm")))]
            spawn_cpal_output_thread(Arc::clone(&self.mixer));
        });
    }

    pub(crate) fn spawn_clip(
        &self,
        clip: DecodedClip,
        left_volume: f32,
        right_volume: f32,
        loop_count: i32,
        rate: f32,
        playing: bool,
        auto_remove_on_end: bool,
    ) -> u64 {
        if playing {
            self.ensure_output_started();
        }
        self.mixer
            .lock()
            .map(|mut m| {
                m.spawn_clip(
                    clip,
                    left_volume,
                    right_volume,
                    loop_count,
                    rate,
                    playing,
                    auto_remove_on_end,
                )
            })
            .unwrap_or(0)
    }

    pub(crate) fn spawn_pcm_stream(&self, sample_rate: u32, channels: u16) -> u64 {
        self.mixer
            .lock()
            .map(|mut m| m.spawn_pcm_stream(sample_rate, channels))
            .unwrap_or(0)
    }

    pub(crate) fn push_pcm_i16(&self, voice_id: u64, samples: &[i16]) {
        if let Ok(mut m) = self.mixer.lock() {
            m.push_pcm_i16(voice_id, samples);
        }
    }

    pub(crate) fn push_pcm_u8(&self, voice_id: u64, samples: &[u8]) {
        if let Ok(mut m) = self.mixer.lock() {
            m.push_pcm_u8(voice_id, samples);
        }
    }

    pub(crate) fn flush_pcm(&self, voice_id: u64) {
        if let Ok(mut m) = self.mixer.lock() {
            m.flush_pcm(voice_id);
        }
    }

    pub(crate) fn set_playing(&self, voice_id: u64, playing: bool) {
        if playing {
            self.ensure_output_started();
        }
        if let Ok(mut m) = self.mixer.lock() {
            m.set_playing(voice_id, playing);
        }
    }

    pub(crate) fn set_volume(&self, voice_id: u64, left: f32, right: f32) {
        if let Ok(mut m) = self.mixer.lock() {
            m.set_volume(voice_id, left, right);
        }
    }

    pub(crate) fn set_loop(&self, voice_id: u64, loop_count: i32) {
        if let Ok(mut m) = self.mixer.lock() {
            m.set_loop(voice_id, loop_count);
        }
    }

    pub(crate) fn set_rate(&self, voice_id: u64, rate: f32) {
        if let Ok(mut m) = self.mixer.lock() {
            m.set_rate(voice_id, rate);
        }
    }

    pub(crate) fn seek_ms(&self, voice_id: u64, position_ms: u32) {
        if let Ok(mut m) = self.mixer.lock() {
            m.seek_ms(voice_id, position_ms);
        }
    }

    pub(crate) fn position_ms(&self, voice_id: u64) -> u32 {
        self.mixer
            .lock()
            .map(|m| m.position_ms(voice_id))
            .unwrap_or(0)
    }

    pub(crate) fn is_playing(&self, voice_id: u64) -> bool {
        self.mixer
            .lock()
            .map(|m| m.is_playing(voice_id))
            .unwrap_or(false)
    }

    pub(crate) fn take_completed(&self, voice_id: u64) -> bool {
        self.mixer
            .lock()
            .map(|mut m| m.take_completed(voice_id))
            .unwrap_or(false)
    }

    pub(crate) fn remove_voice(&self, voice_id: u64) {
        if let Ok(mut m) = self.mixer.lock() {
            m.remove_voice(voice_id);
        }
    }
}

#[cfg(all(feature = "audio", not(target_family = "wasm")))]
fn spawn_cpal_output_thread(mixer: Arc<Mutex<AudioMixer>>) {
    let _ = std::thread::Builder::new()
        .name("winedroid-audio".to_owned())
        .spawn(move || {
            use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

            let host = cpal::default_host();
            let Some(device) = host.default_output_device() else {
                return;
            };
            let Ok(config) = device.default_output_config() else {
                return;
            };
            let sample_rate = config.sample_rate().0;
            let channels = usize::from(config.channels());
            if let Ok(mut m) = mixer.lock() {
                m.set_output_sample_rate(sample_rate);
            }
            let stream_config: cpal::StreamConfig = config.clone().into();
            let err_fn = |_err| {};

            let stream = match config.sample_format() {
                cpal::SampleFormat::F32 => {
                    let mixer_cb = Arc::clone(&mixer);
                    device.build_output_stream(
                        &stream_config,
                        move |data: &mut [f32], _| {
                            if let Ok(mut m) = mixer_cb.try_lock() {
                                m.mix_interleaved_f32(data, channels);
                            } else {
                                data.fill(0.0);
                            }
                        },
                        err_fn,
                        None,
                    )
                }
                cpal::SampleFormat::I16 => {
                    let mixer_cb = Arc::clone(&mixer);
                    let mut scratch: Vec<f32> = Vec::new();
                    device.build_output_stream(
                        &stream_config,
                        move |data: &mut [i16], _| {
                            scratch.resize(data.len(), 0.0);
                            if let Ok(mut m) = mixer_cb.try_lock() {
                                m.mix_interleaved_f32(&mut scratch, channels);
                            } else {
                                scratch.fill(0.0);
                            }
                            for (dst, &src) in data.iter_mut().zip(scratch.iter()) {
                                *dst = (src * 32767.0) as i16;
                            }
                        },
                        err_fn,
                        None,
                    )
                }
                cpal::SampleFormat::U16 => {
                    let mixer_cb = Arc::clone(&mixer);
                    let mut scratch: Vec<f32> = Vec::new();
                    device.build_output_stream(
                        &stream_config,
                        move |data: &mut [u16], _| {
                            scratch.resize(data.len(), 0.0);
                            if let Ok(mut m) = mixer_cb.try_lock() {
                                m.mix_interleaved_f32(&mut scratch, channels);
                            } else {
                                scratch.fill(0.0);
                            }
                            for (dst, &src) in data.iter_mut().zip(scratch.iter()) {
                                *dst = ((src * 0.5 + 0.5) * 65535.0) as u16;
                            }
                        },
                        err_fn,
                        None,
                    )
                }
                _ => return,
            };

            let Ok(stream) = stream else {
                return;
            };
            if stream.play().is_err() {
                return;
            }
            loop {
                std::thread::park();
            }
        });
}
