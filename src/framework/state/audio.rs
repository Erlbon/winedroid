use std::collections::HashMap;

use crate::audio::{shared_audio_engine, DecodedClip};
use crate::dex_interpreter::DexValue;

pub(crate) const STREAM_VOICE_CALL: i32 = 0;
pub(crate) const STREAM_SYSTEM: i32 = 1;
pub(crate) const STREAM_RING: i32 = 2;
pub(crate) const STREAM_MUSIC: i32 = 3;
pub(crate) const STREAM_ALARM: i32 = 4;
pub(crate) const STREAM_NOTIFICATION: i32 = 5;

pub(crate) const ENCODING_PCM_16BIT: i32 = 2;
pub(crate) const ENCODING_PCM_8BIT: i32 = 3;

#[derive(Debug, Clone, Copy)]
pub(crate) struct AudioFormatConfig {
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) encoding: i32,
}

impl Default for AudioFormatConfig {
    fn default() -> Self {
        Self {
            sample_rate: 44_100,
            channels: 2,
            encoding: ENCODING_PCM_16BIT,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct AudioTrackEntry {
    pub(crate) format: AudioFormatConfig,
    pub(crate) voice_id: u64,
    pub(crate) playing: bool,
    pub(crate) paused: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SoundPoolStream {
    pub(crate) voice_id: u64,
    pub(crate) paused: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct SoundPoolEntry {
    pub(crate) next_sound_id: i32,
    pub(crate) next_stream_id: i32,
    pub(crate) clips: HashMap<i32, DecodedClip>,
    pub(crate) streams: HashMap<i32, SoundPoolStream>,
    pub(crate) on_load_complete_listener: Option<DexValue>,
    pub(crate) auto_paused_streams: Vec<i32>,
}

impl Default for SoundPoolEntry {
    fn default() -> Self {
        Self {
            next_sound_id: 1,
            next_stream_id: 1,
            clips: HashMap::new(),
            streams: HashMap::new(),
            on_load_complete_listener: None,
            auto_paused_streams: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct MediaPlayerEntry {
    pub(crate) clip: Option<DecodedClip>,
    pub(crate) voice_id: Option<u64>,
    pub(crate) playing: bool,
    pub(crate) looping: bool,
    pub(crate) left_volume: f32,
    pub(crate) right_volume: f32,
    pub(crate) position_ms: u32,
    pub(crate) on_prepared_listener: Option<DexValue>,
    pub(crate) on_completion_listener: Option<DexValue>,
    pub(crate) on_error_listener: Option<DexValue>,
}

impl Default for MediaPlayerEntry {
    fn default() -> Self {
        Self {
            clip: None,
            voice_id: None,
            playing: false,
            looping: false,
            left_volume: 1.0,
            right_volume: 1.0,
            position_ms: 0,
            on_prepared_listener: None,
            on_completion_listener: None,
            on_error_listener: None,
        }
    }
}

pub(crate) struct AudioState {
    pub(crate) formats: HashMap<String, AudioFormatConfig>,
    pub(crate) audio_tracks: HashMap<String, AudioTrackEntry>,
    pub(crate) sound_pools: HashMap<String, SoundPoolEntry>,
    pub(crate) media_players: HashMap<String, MediaPlayerEntry>,
    pub(crate) stream_volumes: HashMap<i32, i32>,
}

impl AudioState {
    pub(crate) fn new() -> Self {
        Self {
            formats: HashMap::new(),
            audio_tracks: HashMap::new(),
            sound_pools: HashMap::new(),
            media_players: HashMap::new(),
            stream_volumes: HashMap::new(),
        }
    }

    pub(crate) fn max_stream_volume(stream_type: i32) -> i32 {
        match stream_type {
            STREAM_VOICE_CALL => 5,
            STREAM_MUSIC => 15,
            _ => 7,
        }
    }

    fn default_stream_volume(stream_type: i32) -> i32 {
        match stream_type {
            STREAM_VOICE_CALL => 4,
            STREAM_MUSIC => 12,
            STREAM_ALARM => 6,
            STREAM_SYSTEM | STREAM_RING | STREAM_NOTIFICATION => 5,
            _ => (Self::max_stream_volume(stream_type) * 3) / 4,
        }
    }

    pub(crate) fn stream_volume(&self, stream_type: i32) -> i32 {
        self.stream_volumes
            .get(&stream_type)
            .copied()
            .unwrap_or_else(|| Self::default_stream_volume(stream_type))
    }

    pub(crate) fn set_stream_volume(&mut self, stream_type: i32, index: i32) {
        let max_v = Self::max_stream_volume(stream_type);
        self.stream_volumes
            .insert(stream_type, index.clamp(0, max_v));
    }
}

impl Drop for AudioState {
    fn drop(&mut self) {
        if self.audio_tracks.is_empty()
            && self.sound_pools.is_empty()
            && self.media_players.is_empty()
        {
            return;
        }
        let engine = shared_audio_engine();
        for track in self.audio_tracks.values() {
            engine.remove_voice(track.voice_id);
        }
        for pool in self.sound_pools.values() {
            for stream in pool.streams.values() {
                engine.remove_voice(stream.voice_id);
            }
        }
        for player in self.media_players.values() {
            if let Some(voice_id) = player.voice_id {
                engine.remove_voice(voice_id);
            }
        }
    }
}
