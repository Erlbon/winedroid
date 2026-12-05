use std::collections::VecDeque;

use super::decode::DecodedClip;

const MAX_PCM_QUEUE_SECONDS: usize = 2;

enum VoiceSource {
    Clip {
        clip: DecodedClip,
        frame_pos: f64,
        loop_remaining: i32,
    },
    PcmRing {
        sample_rate: u32,
        channels: u16,
        queue: VecDeque<f32>,
        frame_pos: f64,
        frames_consumed: u64,
    },
}

struct MixerVoice {
    id: u64,
    playing: bool,
    left_volume: f32,
    right_volume: f32,
    rate: f32,
    completed: bool,
    auto_remove_on_end: bool,
    source: VoiceSource,
}

pub(crate) struct AudioMixer {
    output_sample_rate: u32,
    next_voice_id: u64,
    voices: Vec<MixerVoice>,
}

impl AudioMixer {
    pub(crate) fn new(output_sample_rate: u32) -> Self {
        Self {
            output_sample_rate: output_sample_rate.max(8_000),
            next_voice_id: 1,
            voices: Vec::new(),
        }
    }

    pub(crate) fn set_output_sample_rate(&mut self, sample_rate: u32) {
        if sample_rate >= 8_000 {
            self.output_sample_rate = sample_rate;
        }
    }

    pub(crate) fn spawn_clip(
        &mut self,
        clip: DecodedClip,
        left_volume: f32,
        right_volume: f32,
        loop_count: i32,
        rate: f32,
        playing: bool,
        auto_remove_on_end: bool,
    ) -> u64 {
        let id = self.alloc_voice_id();
        self.voices.push(MixerVoice {
            id,
            playing,
            left_volume: left_volume.clamp(0.0, 1.0),
            right_volume: right_volume.clamp(0.0, 1.0),
            rate: rate.clamp(0.5, 2.0),
            completed: false,
            auto_remove_on_end,
            source: VoiceSource::Clip {
                clip,
                frame_pos: 0.0,
                loop_remaining: loop_count,
            },
        });
        id
    }

    pub(crate) fn spawn_pcm_stream(&mut self, sample_rate: u32, channels: u16) -> u64 {
        let id = self.alloc_voice_id();
        self.voices.push(MixerVoice {
            id,
            playing: false,
            left_volume: 1.0,
            right_volume: 1.0,
            rate: 1.0,
            completed: false,
            auto_remove_on_end: false,
            source: VoiceSource::PcmRing {
                sample_rate: sample_rate.max(8_000),
                channels: channels.clamp(1, 2),
                queue: VecDeque::new(),
                frame_pos: 0.0,
                frames_consumed: 0,
            },
        });
        id
    }

    pub(crate) fn push_pcm_i16(&mut self, voice_id: u64, samples: &[i16]) {
        let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) else {
            return;
        };
        let VoiceSource::PcmRing {
            sample_rate,
            channels,
            queue,
            ..
        } = &mut voice.source
        else {
            return;
        };
        let max_samples = (*sample_rate as usize) * usize::from(*channels) * MAX_PCM_QUEUE_SECONDS;
        for &s in samples {
            if queue.len() >= max_samples {
                queue.pop_front();
            }
            queue.push_back(f32::from(s) / 32768.0);
        }
    }

    pub(crate) fn push_pcm_u8(&mut self, voice_id: u64, samples: &[u8]) {
        let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) else {
            return;
        };
        let VoiceSource::PcmRing {
            sample_rate,
            channels,
            queue,
            ..
        } = &mut voice.source
        else {
            return;
        };
        let max_samples = (*sample_rate as usize) * usize::from(*channels) * MAX_PCM_QUEUE_SECONDS;
        for &b in samples {
            if queue.len() >= max_samples {
                queue.pop_front();
            }
            queue.push_back((f32::from(b) - 128.0) / 128.0);
        }
    }

    pub(crate) fn flush_pcm(&mut self, voice_id: u64) {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            if let VoiceSource::PcmRing {
                queue, frame_pos, ..
            } = &mut voice.source
            {
                queue.clear();
                *frame_pos = 0.0;
            }
        }
    }

    pub(crate) fn set_playing(&mut self, voice_id: u64, playing: bool) {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            if playing && voice.completed {
                if let VoiceSource::Clip { frame_pos, .. } = &mut voice.source {
                    *frame_pos = 0.0;
                }
                voice.completed = false;
            }
            voice.playing = playing;
        }
    }

    pub(crate) fn set_volume(&mut self, voice_id: u64, left: f32, right: f32) {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            voice.left_volume = left.clamp(0.0, 1.0);
            voice.right_volume = right.clamp(0.0, 1.0);
        }
    }

    pub(crate) fn set_loop(&mut self, voice_id: u64, loop_count: i32) {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            if let VoiceSource::Clip { loop_remaining, .. } = &mut voice.source {
                *loop_remaining = loop_count;
            }
        }
    }

    pub(crate) fn set_rate(&mut self, voice_id: u64, rate: f32) {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            voice.rate = rate.clamp(0.5, 2.0);
        }
    }

    pub(crate) fn seek_ms(&mut self, voice_id: u64, position_ms: u32) {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            if let VoiceSource::Clip {
                clip, frame_pos, ..
            } = &mut voice.source
            {
                let target = (f64::from(position_ms) * f64::from(clip.sample_rate)) / 1000.0;
                let max_frame = clip.frame_count().saturating_sub(1) as f64;
                *frame_pos = target.clamp(0.0, max_frame);
                voice.completed = false;
            }
        }
    }

    pub(crate) fn position_ms(&self, voice_id: u64) -> u32 {
        let Some(voice) = self.voices.iter().find(|v| v.id == voice_id) else {
            return 0;
        };
        match &voice.source {
            VoiceSource::Clip {
                clip, frame_pos, ..
            } => ((*frame_pos * 1000.0) / f64::from(clip.sample_rate.max(1))) as u32,
            VoiceSource::PcmRing {
                sample_rate,
                frames_consumed,
                ..
            } => ((*frames_consumed * 1000) / u64::from((*sample_rate).max(1))) as u32,
        }
    }

    pub(crate) fn is_playing(&self, voice_id: u64) -> bool {
        self.voices
            .iter()
            .find(|v| v.id == voice_id)
            .map(|v| v.playing)
            .unwrap_or(false)
    }

    pub(crate) fn take_completed(&mut self, voice_id: u64) -> bool {
        if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
            if voice.completed {
                voice.completed = false;
                return true;
            }
        }
        false
    }

    pub(crate) fn remove_voice(&mut self, voice_id: u64) {
        self.voices.retain(|v| v.id != voice_id);
    }

    pub(crate) fn mix_interleaved_f32(&mut self, out: &mut [f32], out_channels: usize) {
        out.fill(0.0);
        if out_channels == 0 || out.is_empty() {
            return;
        }
        let out_frames = out.len() / out_channels;
        let out_rate = f64::from(self.output_sample_rate.max(1));

        for voice in &mut self.voices {
            if !voice.playing {
                continue;
            }
            let l_gain = voice.left_volume;
            let r_gain = voice.right_volume;
            match &mut voice.source {
                VoiceSource::Clip {
                    clip,
                    frame_pos,
                    loop_remaining,
                } => {
                    let src_frames = clip.frame_count();
                    if src_frames == 0 {
                        voice.playing = false;
                        voice.completed = true;
                        continue;
                    }
                    let src_ch = usize::from(clip.channels.max(1));
                    let step = (f64::from(clip.sample_rate) / out_rate) * f64::from(voice.rate);
                    let samples = &clip.samples;

                    for f in 0..out_frames {
                        let idx0 = *frame_pos as usize;
                        if idx0 >= src_frames {
                            if *loop_remaining < 0 {
                                *frame_pos = *frame_pos % (src_frames as f64);
                            } else if *loop_remaining > 0 {
                                *loop_remaining -= 1;
                                *frame_pos = *frame_pos % (src_frames as f64);
                            } else {
                                voice.playing = false;
                                voice.completed = true;
                                break;
                            }
                        }
                        let i0 = (*frame_pos as usize).min(src_frames - 1);
                        let frac = (*frame_pos - (i0 as f64)) as f32;
                        let i1 = if i0 + 1 < src_frames {
                            i0 + 1
                        } else if *loop_remaining != 0 {
                            0
                        } else {
                            i0
                        };
                        let (sl, sr) = sample_clip_lerp(samples, src_ch, i0, i1, frac);
                        write_stereo_mix(
                            out,
                            f * out_channels,
                            out_channels,
                            sl * l_gain,
                            sr * r_gain,
                        );

                        *frame_pos += step;
                        if *frame_pos >= src_frames as f64 {
                            if *loop_remaining < 0 {
                                *frame_pos -= src_frames as f64;
                            } else if *loop_remaining > 0 {
                                *loop_remaining -= 1;
                                *frame_pos -= src_frames as f64;
                            } else {
                                *frame_pos = src_frames as f64;
                                voice.playing = false;
                                voice.completed = true;
                                break;
                            }
                        }
                    }
                }
                VoiceSource::PcmRing {
                    sample_rate,
                    channels,
                    queue,
                    frame_pos,
                    frames_consumed,
                } => {
                    let src_ch = usize::from((*channels).max(1));
                    let step = (f64::from(*sample_rate) / out_rate) * f64::from(voice.rate);
                    for f in 0..out_frames {
                        let avail_frames = queue.len() / src_ch;
                        if avail_frames == 0 {
                            break;
                        }
                        let i0 = (*frame_pos as usize).min(avail_frames - 1);
                        let i1 = (i0 + 1).min(avail_frames - 1);
                        let frac = (*frame_pos - (i0 as f64)).clamp(0.0, 1.0) as f32;
                        let (sl, sr) = sample_ring_lerp(queue, src_ch, i0, i1, frac);
                        write_stereo_mix(
                            out,
                            f * out_channels,
                            out_channels,
                            sl * l_gain,
                            sr * r_gain,
                        );

                        *frame_pos += step;
                        let whole = (*frame_pos as usize).min(avail_frames);
                        if whole > 0 {
                            let drop_samples = whole * src_ch;
                            for _ in 0..drop_samples {
                                queue.pop_front();
                            }
                            *frame_pos -= whole as f64;
                            *frames_consumed = frames_consumed.saturating_add(whole as u64);
                        }
                    }
                }
            }
        }

        for s in out.iter_mut() {
            *s = s.clamp(-1.0, 1.0);
        }
        self.voices
            .retain(|v| !(v.auto_remove_on_end && v.completed && !v.playing));
    }

    fn alloc_voice_id(&mut self) -> u64 {
        let id = self.next_voice_id;
        self.next_voice_id = self.next_voice_id.saturating_add(1);
        id
    }
}

#[inline]
fn sample_clip_lerp(samples: &[f32], src_ch: usize, i0: usize, i1: usize, frac: f32) -> (f32, f32) {
    if src_ch == 1 {
        let s0 = samples[i0];
        let s1 = samples[i1];
        let v = s0 + (s1 - s0) * frac;
        (v, v)
    } else {
        let b0 = i0 * 2;
        let b1 = i1 * 2;
        let l = samples[b0] + (samples[b1] - samples[b0]) * frac;
        let r = samples[b0 + 1] + (samples[b1 + 1] - samples[b0 + 1]) * frac;
        (l, r)
    }
}

#[inline]
fn sample_ring_lerp(
    queue: &VecDeque<f32>,
    src_ch: usize,
    i0: usize,
    i1: usize,
    frac: f32,
) -> (f32, f32) {
    if src_ch == 1 {
        let s0 = queue[i0];
        let s1 = queue[i1];
        let v = s0 + (s1 - s0) * frac;
        (v, v)
    } else {
        let b0 = i0 * 2;
        let b1 = i1 * 2;
        let l = queue[b0] + (queue[b1] - queue[b0]) * frac;
        let r = queue[b0 + 1] + (queue[b1 + 1] - queue[b0 + 1]) * frac;
        (l, r)
    }
}

#[inline]
fn write_stereo_mix(out: &mut [f32], base: usize, out_channels: usize, left: f32, right: f32) {
    if out_channels == 1 {
        out[base] += (left + right) * 0.5;
    } else {
        out[base] += left;
        out[base + 1] += right;
    }
}
