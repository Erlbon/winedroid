use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::decode::DecodedClip;
use super::ring::{CommandQueue, PcmRingBuffer, VoiceStatus};

pub(crate) const STREAM_TYPE_COUNT: usize = 8;
pub(crate) const DEFAULT_STREAM_MUSIC: i32 = 3;

pub(crate) enum AudioCommand {
    SpawnClip {
        id: u64,
        clip: DecodedClip,
        stream_type: i32,
        left_volume: f32,
        right_volume: f32,
        loop_count: i32,
        rate: f32,
        playing: bool,
        auto_remove_on_end: bool,
        status: Arc<VoiceStatus>,
    },
    SpawnPcmStream {
        id: u64,
        ring: Arc<PcmRingBuffer>,
        stream_type: i32,
        left_volume: f32,
        right_volume: f32,
        playing: bool,
        auto_remove_on_end: bool,
        base_position_ms: u32,
        status: Arc<VoiceStatus>,
    },
    ReplacePcmRing {
        voice_id: u64,
        ring: Arc<PcmRingBuffer>,
        base_position_ms: u32,
    },
    SetPlaying {
        voice_id: u64,
        playing: bool,
    },
    SetVolume {
        voice_id: u64,
        left: f32,
        right: f32,
    },
    SetLoop {
        voice_id: u64,
        loop_count: i32,
    },
    SetRate {
        voice_id: u64,
        rate: f32,
    },
    SeekMs {
        voice_id: u64,
        position_ms: u32,
    },
    SetVoiceStreamType {
        voice_id: u64,
        stream_type: i32,
    },
    SetStreamGain {
        stream_type: i32,
        gain: f32,
    },
    RemoveVoice {
        voice_id: u64,
    },
}

enum VoiceSource {
    Clip {
        clip: DecodedClip,
        frame_pos: f64,
        loop_remaining: i32,
    },
    PcmRing {
        ring: Arc<PcmRingBuffer>,
        frame_pos: f64,
        base_position_ms: u32,
    },
}

struct MixerVoice {
    id: u64,
    stream_type: usize,
    playing: bool,
    left_volume: f32,
    right_volume: f32,
    rate: f32,
    completed: bool,
    auto_remove_on_end: bool,
    status: Arc<VoiceStatus>,
    source: VoiceSource,
}

pub(crate) struct AudioMixer {
    output_sample_rate: u32,
    stream_gains: [f32; STREAM_TYPE_COUNT],
    voices: Vec<MixerVoice>,
}

fn stream_slot(stream_type: i32) -> usize {
    if (0..STREAM_TYPE_COUNT as i32).contains(&stream_type) {
        stream_type as usize
    } else {
        DEFAULT_STREAM_MUSIC as usize
    }
}

impl AudioMixer {
    pub(crate) fn new(output_sample_rate: u32) -> Self {
        Self {
            output_sample_rate: output_sample_rate.max(8_000),
            stream_gains: [1.0; STREAM_TYPE_COUNT],
            voices: Vec::with_capacity(32),
        }
    }

    pub(crate) fn set_output_sample_rate(&mut self, sample_rate: u32) {
        if sample_rate >= 8_000 {
            self.output_sample_rate = sample_rate;
        }
    }

    pub(crate) fn drain_commands(&mut self, queue: &CommandQueue<AudioCommand>) {
        while let Some(cmd) = queue.pop() {
            self.apply_command(cmd);
        }
    }

    pub(crate) fn apply_command(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::SpawnClip {
                id,
                clip,
                stream_type,
                left_volume,
                right_volume,
                loop_count,
                rate,
                playing,
                auto_remove_on_end,
                status,
            } => {
                self.voices.push(MixerVoice {
                    id,
                    stream_type: stream_slot(stream_type),
                    playing,
                    left_volume: left_volume.clamp(0.0, 1.0),
                    right_volume: right_volume.clamp(0.0, 1.0),
                    rate: rate.clamp(0.5, 2.0),
                    completed: false,
                    auto_remove_on_end,
                    status,
                    source: VoiceSource::Clip {
                        clip,
                        frame_pos: 0.0,
                        loop_remaining: loop_count,
                    },
                });
            }
            AudioCommand::SpawnPcmStream {
                id,
                ring,
                stream_type,
                left_volume,
                right_volume,
                playing,
                auto_remove_on_end,
                base_position_ms,
                status,
            } => {
                self.voices.push(MixerVoice {
                    id,
                    stream_type: stream_slot(stream_type),
                    playing,
                    left_volume: left_volume.clamp(0.0, 1.0),
                    right_volume: right_volume.clamp(0.0, 1.0),
                    rate: 1.0,
                    completed: false,
                    auto_remove_on_end,
                    status,
                    source: VoiceSource::PcmRing {
                        ring,
                        frame_pos: 0.0,
                        base_position_ms,
                    },
                });
            }
            AudioCommand::ReplacePcmRing {
                voice_id,
                ring,
                base_position_ms,
            } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    if let VoiceSource::PcmRing {
                        ring: old_ring,
                        frame_pos,
                        base_position_ms: base_ms,
                    } = &mut voice.source
                    {
                        *old_ring = ring;
                        *frame_pos = 0.0;
                        *base_ms = base_position_ms;
                        voice.completed = false;
                        voice
                            .status
                            .position_ms
                            .store(base_position_ms, Ordering::Release);
                    }
                }
            }
            AudioCommand::SetPlaying { voice_id, playing } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    if playing && voice.completed {
                        if let VoiceSource::Clip { frame_pos, .. } = &mut voice.source {
                            *frame_pos = 0.0;
                        }
                        voice.completed = false;
                        voice.status.completed.store(false, Ordering::Release);
                    }
                    voice.playing = playing;
                    voice.status.playing.store(playing, Ordering::Release);
                }
            }
            AudioCommand::SetVolume {
                voice_id,
                left,
                right,
            } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    voice.left_volume = left.clamp(0.0, 1.0);
                    voice.right_volume = right.clamp(0.0, 1.0);
                }
            }
            AudioCommand::SetLoop {
                voice_id,
                loop_count,
            } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    if let VoiceSource::Clip { loop_remaining, .. } = &mut voice.source {
                        *loop_remaining = loop_count;
                    }
                }
            }
            AudioCommand::SetRate { voice_id, rate } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    voice.rate = rate.clamp(0.5, 2.0);
                }
            }
            AudioCommand::SeekMs {
                voice_id,
                position_ms,
            } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    if let VoiceSource::Clip {
                        clip, frame_pos, ..
                    } = &mut voice.source
                    {
                        let target =
                            (f64::from(position_ms) * f64::from(clip.sample_rate)) / 1000.0;
                        let max_frame = clip.frame_count().saturating_sub(1) as f64;
                        *frame_pos = target.clamp(0.0, max_frame);
                        voice.completed = false;
                        voice.status.completed.store(false, Ordering::Release);
                        voice
                            .status
                            .position_ms
                            .store(position_ms, Ordering::Release);
                    }
                }
            }
            AudioCommand::SetVoiceStreamType {
                voice_id,
                stream_type,
            } => {
                if let Some(voice) = self.voices.iter_mut().find(|v| v.id == voice_id) {
                    voice.stream_type = stream_slot(stream_type);
                }
            }
            AudioCommand::SetStreamGain { stream_type, gain } => {
                self.stream_gains[stream_slot(stream_type)] = gain.clamp(0.0, 1.0);
            }
            AudioCommand::RemoveVoice { voice_id } => {
                if let Some(pos) = self.voices.iter().position(|v| v.id == voice_id) {
                    let removed = self.voices.swap_remove(pos);
                    removed.status.playing.store(false, Ordering::Release);
                    removed.status.alive.store(false, Ordering::Release);
                }
            }
        }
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
            let stream_gain = self.stream_gains[voice.stream_type];
            let l_gain = voice.left_volume * stream_gain;
            let r_gain = voice.right_volume * stream_gain;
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
                        voice.status.playing.store(false, Ordering::Release);
                        voice.status.completed.store(true, Ordering::Release);
                        continue;
                    }
                    let src_ch = usize::from(clip.channels.max(1));
                    let step = (f64::from(clip.sample_rate) / out_rate) * f64::from(voice.rate);
                    let samples = SliceSamples(&clip.samples);

                    for f in 0..out_frames {
                        let idx0 = *frame_pos as usize;
                        if idx0 >= src_frames {
                            if *loop_remaining < 0 {
                                *frame_pos %= src_frames as f64;
                            } else if *loop_remaining > 0 {
                                *loop_remaining -= 1;
                                *frame_pos %= src_frames as f64;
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
                        let (sl, sr) = sample_lerp(&samples, src_ch, i0, i1, frac);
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

                    let pos_ms =
                        ((*frame_pos * 1000.0) / f64::from(clip.sample_rate.max(1))) as u32;
                    voice.status.position_ms.store(pos_ms, Ordering::Release);
                    if !voice.playing {
                        voice.status.playing.store(false, Ordering::Release);
                    }
                    if voice.completed {
                        voice.status.completed.store(true, Ordering::Release);
                    }
                }
                VoiceSource::PcmRing {
                    ring,
                    frame_pos,
                    base_position_ms,
                } => {
                    let src_ch = usize::from(ring.channels());
                    let src_rate = ring.sample_rate();
                    let step = (f64::from(src_rate) / out_rate) * f64::from(voice.rate);
                    let samples = RingSamples(ring.as_ref());

                    for f in 0..out_frames {
                        let avail_frames = ring.available_read_frames();
                        if avail_frames == 0 {
                            if ring.is_eof() {
                                voice.playing = false;
                                voice.completed = true;
                            }
                            break;
                        }
                        let i0 = (*frame_pos as usize).min(avail_frames - 1);
                        let i1 = (i0 + 1).min(avail_frames - 1);
                        let frac = (*frame_pos - (i0 as f64)).clamp(0.0, 1.0) as f32;
                        let (sl, sr) = sample_lerp(&samples, src_ch, i0, i1, frac);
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
                            ring.advance_frames(whole);
                            *frame_pos -= whole as f64;
                        }
                    }

                    let elapsed_ms =
                        ((ring.frames_consumed() * 1000) / u64::from(src_rate.max(1))) as u32;
                    let pos_ms = base_position_ms.saturating_add(elapsed_ms);
                    voice.status.position_ms.store(pos_ms, Ordering::Release);
                    if !voice.playing {
                        voice.status.playing.store(false, Ordering::Release);
                    }
                    if voice.completed {
                        voice.status.completed.store(true, Ordering::Release);
                    }
                }
            }
        }

        for s in out.iter_mut() {
            *s = s.clamp(-1.0, 1.0);
        }

        let mut i = 0;
        while i < self.voices.len() {
            let remove = self.voices[i].auto_remove_on_end
                && self.voices[i].completed
                && !self.voices[i].playing;
            if remove {
                let removed = self.voices.swap_remove(i);
                removed.status.alive.store(false, Ordering::Release);
            } else {
                i += 1;
            }
        }
    }
}

trait SampleSource {
    fn get_sample(&self, index: usize) -> f32;
}

struct SliceSamples<'a>(&'a [f32]);

impl SampleSource for SliceSamples<'_> {
    #[inline]
    fn get_sample(&self, index: usize) -> f32 {
        self.0[index]
    }
}

struct RingSamples<'a>(&'a PcmRingBuffer);

impl SampleSource for RingSamples<'_> {
    #[inline]
    fn get_sample(&self, index: usize) -> f32 {
        self.0.peek_sample(index)
    }
}

#[inline]
fn sample_lerp<S: SampleSource>(
    samples: &S,
    src_ch: usize,
    i0: usize,
    i1: usize,
    frac: f32,
) -> (f32, f32) {
    if src_ch == 1 {
        let s0 = samples.get_sample(i0);
        let s1 = samples.get_sample(i1);
        let v = s0 + (s1 - s0) * frac;
        (v, v)
    } else {
        let b0 = i0 * 2;
        let b1 = i1 * 2;
        let l0 = samples.get_sample(b0);
        let l1 = samples.get_sample(b1);
        let r0 = samples.get_sample(b0 + 1);
        let r1 = samples.get_sample(b1 + 1);
        (l0 + (l1 - l0) * frac, r0 + (r1 - r0) * frac)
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
