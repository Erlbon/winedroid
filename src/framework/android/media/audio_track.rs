use crate::audio::shared_audio_engine;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::{
    AudioFormatConfig, AudioTrackEntry, ENCODING_PCM_16BIT, ENCODING_PCM_8BIT,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, ACC_PUBLIC, ACC_STATIC,
};

use super::{dex_value_as_f32, noop_void, return_self};

const ENCODING_PCM_FLOAT: i32 = 4;
const CHANNEL_OUT_MONO: i32 = 4;
const CHANNEL_OUT_STEREO: i32 = 12;
const CHANNEL_CONFIGURATION_MONO: i32 = 2;
const CHANNEL_CONFIGURATION_STEREO: i32 = 3;

const MODE_STATIC: i32 = 0;
const MODE_STREAM: i32 = 1;
const PLAYSTATE_STOPPED: i32 = 1;
const PLAYSTATE_PAUSED: i32 = 2;
const PLAYSTATE_PLAYING: i32 = 3;
const SUCCESS: i32 = 0;

// cite: frameworks-base AudioAttributes.java#AudioAttributes, Builder
// cite: frameworks-base AudioFormat.java#AudioFormat, Builder
// cite: frameworks-base AudioTrack.java#AudioTrack, Builder
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioAttributes;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioAttributes$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AudioAttributes.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base AudioAttributes.java#setUsage
            MethodSpec {
                name: "setUsage",
                proto: "(I)Landroid/media/AudioAttributes$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base AudioAttributes.java#setContentType
            MethodSpec {
                name: "setContentType",
                proto: "(I)Landroid/media/AudioAttributes$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base AudioAttributes.java#setFlags
            MethodSpec {
                name: "setFlags",
                proto: "(I)Landroid/media/AudioAttributes$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base AudioAttributes.java#build
            MethodSpec {
                name: "build",
                proto: "()Landroid/media/AudioAttributes;",
                handler: build_audio_attributes,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioFormat;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        // cite: frameworks-base AudioFormat.java#ENCODING_PCM_16BIT, ENCODING_PCM_8BIT, ENCODING_PCM_FLOAT, CHANNEL_OUT_MONO, CHANNEL_OUT_STEREO
        static_fields: &[
            StaticFieldSpec::int("ENCODING_PCM_16BIT", ENCODING_PCM_16BIT),
            StaticFieldSpec::int("ENCODING_PCM_8BIT", ENCODING_PCM_8BIT),
            StaticFieldSpec::int("ENCODING_PCM_FLOAT", ENCODING_PCM_FLOAT),
            StaticFieldSpec::int("CHANNEL_OUT_MONO", CHANNEL_OUT_MONO),
            StaticFieldSpec::int("CHANNEL_OUT_STEREO", CHANNEL_OUT_STEREO),
        ],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioFormat$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AudioFormat.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: audio_format_builder_init,
            },
            // cite: frameworks-base AudioFormat.java#setEncoding
            MethodSpec {
                name: "setEncoding",
                proto: "(I)Landroid/media/AudioFormat$Builder;",
                handler: audio_format_builder_set_encoding,
            },
            // cite: frameworks-base AudioFormat.java#setSampleRate
            MethodSpec {
                name: "setSampleRate",
                proto: "(I)Landroid/media/AudioFormat$Builder;",
                handler: audio_format_builder_set_sample_rate,
            },
            // cite: frameworks-base AudioFormat.java#setChannelMask
            MethodSpec {
                name: "setChannelMask",
                proto: "(I)Landroid/media/AudioFormat$Builder;",
                handler: audio_format_builder_set_channel_mask,
            },
            // cite: frameworks-base AudioFormat.java#build
            MethodSpec {
                name: "build",
                proto: "()Landroid/media/AudioFormat;",
                handler: build_audio_format,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioTrack$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AudioTrack.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: audio_track_builder_init,
            },
            // cite: frameworks-base AudioTrack.java#setAudioAttributes
            MethodSpec {
                name: "setAudioAttributes",
                proto: "(Landroid/media/AudioAttributes;)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base AudioTrack.java#setAudioFormat
            MethodSpec {
                name: "setAudioFormat",
                proto: "(Landroid/media/AudioFormat;)Landroid/media/AudioTrack$Builder;",
                handler: audio_track_builder_set_format,
            },
            // cite: frameworks-base AudioTrack.java#setBufferSizeInBytes
            MethodSpec {
                name: "setBufferSizeInBytes",
                proto: "(I)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base AudioTrack.java#setTransferMode
            MethodSpec {
                name: "setTransferMode",
                proto: "(I)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base AudioTrack.java#build
            MethodSpec {
                name: "build",
                proto: "()Landroid/media/AudioTrack;",
                handler: build_audio_track,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioTrack;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        // cite: frameworks-base AudioTrack.java#MODE_STATIC, MODE_STREAM, PLAYSTATE_STOPPED, PLAYSTATE_PAUSED, PLAYSTATE_PLAYING, SUCCESS
        static_fields: &[
            StaticFieldSpec::int("MODE_STATIC", MODE_STATIC),
            StaticFieldSpec::int("MODE_STREAM", MODE_STREAM),
            StaticFieldSpec::int("PLAYSTATE_STOPPED", PLAYSTATE_STOPPED),
            StaticFieldSpec::int("PLAYSTATE_PAUSED", PLAYSTATE_PAUSED),
            StaticFieldSpec::int("PLAYSTATE_PLAYING", PLAYSTATE_PLAYING),
            StaticFieldSpec::int("SUCCESS", SUCCESS),
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AudioTrack.java#AudioTrack
            MethodSpec {
                name: "<init>",
                proto: "(IIIIII)V",
                handler: audio_track_init_legacy,
            },
            // cite: frameworks-base AudioTrack.java#AudioTrack
            MethodSpec {
                name: "<init>",
                proto: "(IIIIIII)V",
                handler: audio_track_init_legacy,
            },
            // cite: frameworks-base AudioTrack.java#getMinBufferSize
            MethodSpec {
                name: "getMinBufferSize",
                proto: "(III)I",
                handler: audio_track_get_min_buffer_size,
            },
            // cite: frameworks-base AudioTrack.java#write
            MethodSpec {
                name: "write",
                proto: "([SII)I",
                handler: audio_track_write_shorts,
            },
            // cite: frameworks-base AudioTrack.java#write
            MethodSpec {
                name: "write",
                proto: "([BII)I",
                handler: audio_track_write_bytes,
            },
            // cite: frameworks-base AudioTrack.java#play
            MethodSpec {
                name: "play",
                proto: "()V",
                handler: audio_track_play,
            },
            // cite: frameworks-base AudioTrack.java#pause
            MethodSpec {
                name: "pause",
                proto: "()V",
                handler: audio_track_pause,
            },
            // cite: frameworks-base AudioTrack.java#stop
            MethodSpec {
                name: "stop",
                proto: "()V",
                handler: audio_track_stop,
            },
            // cite: frameworks-base AudioTrack.java#flush
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: audio_track_flush,
            },
            // cite: frameworks-base AudioTrack.java#release
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: audio_track_release,
            },
            // cite: frameworks-base AudioTrack.java#setVolume
            MethodSpec {
                name: "setVolume",
                proto: "(F)I",
                handler: audio_track_set_volume,
            },
            // cite: frameworks-base AudioTrack.java#setStereoVolume
            MethodSpec {
                name: "setStereoVolume",
                proto: "(FF)I",
                handler: audio_track_set_stereo_volume,
            },
            // cite: frameworks-base AudioTrack.java#getPlayState
            MethodSpec {
                name: "getPlayState",
                proto: "()I",
                handler: audio_track_get_play_state,
            },
        ],
    },
];

fn channels_from_mask(channel_mask: i32) -> u16 {
    match channel_mask {
        CHANNEL_OUT_MONO | CHANNEL_CONFIGURATION_MONO | 1 => 1,
        CHANNEL_OUT_STEREO | CHANNEL_CONFIGURATION_STEREO => 2,
        other if (other as u32).count_ones() == 1 => 1,
        _ => 2,
    }
}

fn build_audio_attributes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let attrs = call.alloc_object("Landroid/media/AudioAttributes;");
    Ok(Some(DexExecutionResult::Value(attrs)))
}

fn audio_format_builder_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.audio_mut()
        .formats
        .insert(key, AudioFormatConfig::default());
    Ok(Some(DexExecutionResult::Void))
}

fn audio_format_builder_set_encoding(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(encoding)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.audio_mut().formats.entry(key).or_default().encoding = *encoding;
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

fn audio_format_builder_set_sample_rate(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(rate)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if *rate > 0 {
        call.audio_mut().formats.entry(key).or_default().sample_rate = *rate as u32;
    }
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

fn audio_format_builder_set_channel_mask(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(mask)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.audio_mut().formats.entry(key).or_default().channels = channels_from_mask(*mask);
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

fn build_audio_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let bkey = call.value_identity_key(receiver);
    let cfg = call.audio().formats.get(&bkey).copied().unwrap_or_default();
    let format_obj = call.alloc_object("Landroid/media/AudioFormat;");
    let fkey = call.value_identity_key(&format_obj);
    call.audio_mut().formats.insert(fkey, cfg);
    Ok(Some(DexExecutionResult::Value(format_obj)))
}

fn audio_track_builder_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.audio_mut()
        .formats
        .insert(key, AudioFormatConfig::default());
    Ok(Some(DexExecutionResult::Void))
}

fn audio_track_builder_set_format(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, format_arg]) = call.args() else {
        return Ok(None);
    };
    let fkey = call.value_identity_key(format_arg);
    let bkey = call.value_identity_key(receiver);
    let cfg = call.audio().formats.get(&fkey).copied().unwrap_or_default();
    call.audio_mut().formats.insert(bkey, cfg);
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

fn build_audio_track(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let bkey = call.value_identity_key(receiver);
    let cfg = call.audio().formats.get(&bkey).copied().unwrap_or_default();
    let track = call.alloc_object("Landroid/media/AudioTrack;");
    let tkey = call.value_identity_key(&track);
    let voice_id = shared_audio_engine().spawn_pcm_stream(cfg.sample_rate, cfg.channels);
    call.audio_mut().audio_tracks.insert(
        tkey,
        AudioTrackEntry {
            format: cfg,
            voice_id,
            playing: false,
            paused: false,
        },
    );
    Ok(Some(DexExecutionResult::Value(track)))
}

// cite: frameworks-base AudioTrack.java#AudioTrack
fn audio_track_init_legacy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let sample_rate = match call.arg(2) {
        Some(DexValue::Int(r)) if *r > 0 => *r as u32,
        _ => 44_100,
    };
    let channels = match call.arg(3) {
        Some(DexValue::Int(mask)) => channels_from_mask(*mask),
        _ => 2,
    };
    let encoding = match call.arg(4) {
        Some(DexValue::Int(enc)) => *enc,
        _ => ENCODING_PCM_16BIT,
    };
    let cfg = AudioFormatConfig {
        sample_rate,
        channels,
        encoding,
    };
    let tkey = call.value_identity_key(receiver);
    let voice_id = shared_audio_engine().spawn_pcm_stream(cfg.sample_rate, cfg.channels);
    call.audio_mut().audio_tracks.insert(
        tkey,
        AudioTrackEntry {
            format: cfg,
            voice_id,
            playing: false,
            paused: false,
        },
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioTrack.java#getMinBufferSize
fn audio_track_get_min_buffer_size(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(sample_rate), DexValue::Int(channel_cfg), DexValue::Int(audio_fmt)]) =
        call.args()
    else {
        return Ok(None);
    };
    if *sample_rate < 4_000 || *sample_rate > 192_000 {
        return Ok(Some(DexExecutionResult::Int(-2)));
    }
    let ch = i32::from(channels_from_mask(*channel_cfg));
    let bps = match *audio_fmt {
        ENCODING_PCM_8BIT => 1,
        ENCODING_PCM_FLOAT => 4,
        _ => 2,
    };
    let frames = (*sample_rate / 25).max(256);
    Ok(Some(DexExecutionResult::Int(frames * ch * bps)))
}

// cite: frameworks-base AudioTrack.java#write
fn audio_track_write_shorts(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, array, DexValue::Int(offset), DexValue::Int(size)]) = call.args() else {
        return Ok(None);
    };
    if *offset < 0 || *size <= 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let start = *offset as usize;
    let count = *size as usize;
    let end = start.saturating_add(count);
    let key = call.value_identity_key(receiver);
    let voice_id = call.audio().audio_tracks.get(&key).map(|t| t.voice_id);
    if let (Some(voice_id), Some(values)) =
        (voice_id, call.vm().array_slice_values(array, start, end))
    {
        let mut pcm = Vec::with_capacity(values.len());
        for v in values {
            match v {
                DexValue::Int(s) => pcm.push(s as i16),
                _ => pcm.push(0),
            }
        }
        shared_audio_engine().push_pcm_i16(voice_id, &pcm);
        return Ok(Some(DexExecutionResult::Int(pcm.len() as i32)));
    }
    Ok(Some(DexExecutionResult::Int(*size)))
}

// cite: frameworks-base AudioTrack.java#write
fn audio_track_write_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, array, DexValue::Int(offset), DexValue::Int(size)]) = call.args() else {
        return Ok(None);
    };
    if *offset < 0 || *size <= 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let start = *offset as usize;
    let count = *size as usize;
    let end = start.saturating_add(count);
    let key = call.value_identity_key(receiver);
    let info = call
        .audio()
        .audio_tracks
        .get(&key)
        .map(|t| (t.voice_id, t.format.encoding));
    if let (Some((voice_id, encoding)), Some(values)) =
        (info, call.vm().array_slice_values(array, start, end))
    {
        let bytes: Vec<u8> = values
            .into_iter()
            .map(|v| match v {
                DexValue::Int(b) => b as u8,
                _ => 0,
            })
            .collect();
        if encoding == ENCODING_PCM_8BIT {
            shared_audio_engine().push_pcm_u8(voice_id, &bytes);
        } else {
            let pcm: Vec<i16> = bytes
                .chunks_exact(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]))
                .collect();
            shared_audio_engine().push_pcm_i16(voice_id, &pcm);
        }
        return Ok(Some(DexExecutionResult::Int(bytes.len() as i32)));
    }
    Ok(Some(DexExecutionResult::Int(*size)))
}

// cite: frameworks-base AudioTrack.java#play
fn audio_track_play(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().audio_tracks.get_mut(&key) {
        entry.playing = true;
        entry.paused = false;
        crate::trace::event(
            "audio",
            format!(
                "AudioTrack.play rate={}Hz ch={}",
                entry.format.sample_rate, entry.format.channels
            ),
        );
        shared_audio_engine().set_playing(entry.voice_id, true);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioTrack.java#pause
fn audio_track_pause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().audio_tracks.get_mut(&key) {
        entry.playing = false;
        entry.paused = true;
        shared_audio_engine().set_playing(entry.voice_id, false);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioTrack.java#stop
fn audio_track_stop(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().audio_tracks.get_mut(&key) {
        entry.playing = false;
        entry.paused = false;
        shared_audio_engine().set_playing(entry.voice_id, false);
        shared_audio_engine().flush_pcm(entry.voice_id);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioTrack.java#flush
fn audio_track_flush(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio().audio_tracks.get(&key) {
        shared_audio_engine().flush_pcm(entry.voice_id);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioTrack.java#release
fn audio_track_release(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().audio_tracks.remove(&key) {
        shared_audio_engine().remove_voice(entry.voice_id);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioTrack.java#setVolume
fn audio_track_set_volume(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, gain_val]) = call.args() else {
        return Ok(None);
    };
    let gain = dex_value_as_f32(gain_val, 1.0);
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio().audio_tracks.get(&key) {
        shared_audio_engine().set_volume(entry.voice_id, gain, gain);
    }
    Ok(Some(DexExecutionResult::Int(SUCCESS)))
}

// cite: frameworks-base AudioTrack.java#setStereoVolume
fn audio_track_set_stereo_volume(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, left_val, right_val]) = call.args() else {
        return Ok(None);
    };
    let left = dex_value_as_f32(left_val, 1.0);
    let right = dex_value_as_f32(right_val, 1.0);
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio().audio_tracks.get(&key) {
        shared_audio_engine().set_volume(entry.voice_id, left, right);
    }
    Ok(Some(DexExecutionResult::Int(SUCCESS)))
}

// cite: frameworks-base AudioTrack.java#getPlayState
fn audio_track_get_play_state(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let state = match call.audio().audio_tracks.get(&key) {
        Some(entry) if entry.playing => PLAYSTATE_PLAYING,
        Some(entry) if entry.paused => PLAYSTATE_PAUSED,
        _ => PLAYSTATE_STOPPED,
    };
    Ok(Some(DexExecutionResult::Int(state)))
}
