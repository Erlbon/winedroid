use crate::audio::{shared_audio_engine, DecodedClip};
use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::{
    SoundPoolBuilderConfig, SoundPoolEntry, SoundPoolStream, STREAM_MUSIC,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
    ACC_STATIC,
};

use super::{
    decode_clip_from_slice, dex_value_as_f32, resolve_asset_fd_slice,
    resolve_file_descriptor_slice, resolve_path_slice, resolve_raw_resource_slice,
    unpack_two_longs,
};

// cite: frameworks-base SoundPool.java#SoundPool, Builder, OnLoadCompleteListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/media/SoundPool$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SoundPool.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: builder_init,
            },
            // cite: frameworks-base SoundPool.java#setMaxStreams
            MethodSpec {
                name: "setMaxStreams",
                proto: "(I)Landroid/media/SoundPool$Builder;",
                handler: builder_set_max_streams,
            },
            // cite: frameworks-base SoundPool.java#setAudioAttributes
            MethodSpec {
                name: "setAudioAttributes",
                proto: "(Landroid/media/AudioAttributes;)Landroid/media/SoundPool$Builder;",
                handler: builder_set_audio_attributes,
            },
            // cite: frameworks-base SoundPool.java#build
            MethodSpec {
                name: "build",
                proto: "()Landroid/media/SoundPool;",
                handler: build_sound_pool,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/SoundPool$OnLoadCompleteListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/SoundPool;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SoundPool.java#SoundPool
            MethodSpec {
                name: "<init>",
                proto: "(III)V",
                handler: sound_pool_init,
            },
            // cite: frameworks-base SoundPool.java#load
            MethodSpec {
                name: "load",
                proto: "(Landroid/content/Context;II)I",
                handler: sound_pool_load_res,
            },
            // cite: frameworks-base SoundPool.java#load
            MethodSpec {
                name: "load",
                proto: "(Ljava/lang/String;I)I",
                handler: sound_pool_load_path,
            },
            // cite: frameworks-base SoundPool.java#load
            MethodSpec {
                name: "load",
                proto: "(Landroid/content/res/AssetFileDescriptor;I)I",
                handler: sound_pool_load_afd,
            },
            // cite: frameworks-base SoundPool.java#load
            MethodSpec {
                name: "load",
                proto: "(Ljava/io/FileDescriptor;JJI)I",
                handler: sound_pool_load_fd,
            },
            // cite: frameworks-base SoundPool.java#play
            MethodSpec {
                name: "play",
                proto: "(IFFIIF)I",
                handler: sound_pool_play,
            },
            // cite: frameworks-base SoundPool.java#pause
            MethodSpec {
                name: "pause",
                proto: "(I)V",
                handler: sound_pool_pause,
            },
            // cite: frameworks-base SoundPool.java#resume
            MethodSpec {
                name: "resume",
                proto: "(I)V",
                handler: sound_pool_resume,
            },
            // cite: frameworks-base SoundPool.java#autoPause
            MethodSpec {
                name: "autoPause",
                proto: "()V",
                handler: sound_pool_auto_pause,
            },
            // cite: frameworks-base SoundPool.java#autoResume
            MethodSpec {
                name: "autoResume",
                proto: "()V",
                handler: sound_pool_auto_resume,
            },
            // cite: frameworks-base SoundPool.java#stop
            MethodSpec {
                name: "stop",
                proto: "(I)V",
                handler: sound_pool_stop,
            },
            // cite: frameworks-base SoundPool.java#unload
            MethodSpec {
                name: "unload",
                proto: "(I)Z",
                handler: sound_pool_unload_bool,
            },
            // cite: frameworks-base SoundPool.java#unload
            MethodSpec {
                name: "unload",
                proto: "(I)V",
                handler: sound_pool_unload_void,
            },
            // cite: frameworks-base SoundPool.java#setLoop
            MethodSpec {
                name: "setLoop",
                proto: "(II)V",
                handler: sound_pool_set_loop,
            },
            // cite: frameworks-base SoundPool.java#setVolume
            MethodSpec {
                name: "setVolume",
                proto: "(IFF)V",
                handler: sound_pool_set_volume,
            },
            // cite: frameworks-base SoundPool.java#setVolume
            MethodSpec {
                name: "setVolume",
                proto: "(IF)V",
                handler: sound_pool_set_volume_single,
            },
            // cite: frameworks-base SoundPool.java#setRate
            MethodSpec {
                name: "setRate",
                proto: "(IF)V",
                handler: sound_pool_set_rate,
            },
            // cite: frameworks-base SoundPool.java#setPriority
            MethodSpec {
                name: "setPriority",
                proto: "(II)V",
                handler: sound_pool_set_priority,
            },
            // cite: frameworks-base SoundPool.java#release
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: sound_pool_release,
            },
            // cite: frameworks-base SoundPool.java#setOnLoadCompleteListener
            MethodSpec {
                name: "setOnLoadCompleteListener",
                proto: "(Landroid/media/SoundPool$OnLoadCompleteListener;)V",
                handler: sound_pool_set_on_load_complete_listener,
            },
        ],
    },
];

fn builder_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.audio_mut()
        .sound_pool_builders
        .insert(key, SoundPoolBuilderConfig::default());
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#setMaxStreams
fn builder_set_max_streams(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(max_streams)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let key = call.value_identity_key(&receiver);
    call.audio_mut()
        .sound_pool_builders
        .entry(key)
        .or_default()
        .max_streams = (*max_streams).max(1) as usize;
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: frameworks-base SoundPool.java#setAudioAttributes
fn builder_set_audio_attributes(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, attrs]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let attrs_key = call.value_identity_key(attrs);
    let stream_type = call
        .audio()
        .attributes_streams
        .get(&attrs_key)
        .copied()
        .unwrap_or(STREAM_MUSIC);
    let key = call.value_identity_key(&receiver);
    call.audio_mut()
        .sound_pool_builders
        .entry(key)
        .or_default()
        .stream_type = stream_type;
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: frameworks-base SoundPool.java#build
fn build_sound_pool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let cfg = call
        .arg(0)
        .map(|builder| call.value_identity_key(builder))
        .and_then(|key| call.audio().sound_pool_builders.get(&key).copied())
        .unwrap_or_default();
    let pool = call.alloc_object("Landroid/media/SoundPool;");
    let key = call.value_identity_key(&pool);
    call.audio_mut().sound_pools.insert(
        key,
        SoundPoolEntry {
            max_streams: cfg.max_streams.max(1),
            stream_type: cfg.stream_type,
            ..SoundPoolEntry::default()
        },
    );
    Ok(Some(DexExecutionResult::Value(pool)))
}

// cite: frameworks-base SoundPool.java#SoundPool
fn sound_pool_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let max_streams = match call.arg(1) {
        Some(DexValue::Int(v)) => (*v).max(1) as usize,
        _ => 1,
    };
    let stream_type = match call.arg(2) {
        Some(DexValue::Int(v)) => *v,
        _ => STREAM_MUSIC,
    };
    let key = call.value_identity_key(receiver);
    call.audio_mut().sound_pools.insert(
        key,
        SoundPoolEntry {
            max_streams,
            stream_type,
            ..SoundPoolEntry::default()
        },
    );
    Ok(Some(DexExecutionResult::Void))
}

fn sound_pool_set_on_load_complete_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, listener]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let listener = if matches!(listener, DexValue::Null) {
        None
    } else {
        Some(listener.clone())
    };
    call.audio_mut()
        .sound_pools
        .entry(key)
        .or_default()
        .on_load_complete_listener = listener;
    Ok(Some(DexExecutionResult::Void))
}

fn prune_dead_streams(entry: &mut SoundPoolEntry) {
    let engine = shared_audio_engine();
    entry
        .streams
        .retain(|_, stream| engine.is_voice_alive(stream.voice_id));
}

fn finish_sound_pool_load(
    call: &mut FrameworkCall<'_>,
    receiver: DexValue,
    clip: Option<DecodedClip>,
) -> Result<Option<DexExecutionResult>> {
    let key = call.value_identity_key(&receiver);
    let (sound_id, listener) = {
        let mut audio = call.audio_mut();
        let entry = audio.sound_pools.entry(key).or_default();
        let id = entry.next_sound_id.max(1);
        entry.next_sound_id = id.saturating_add(1);
        if let Some(decoded) = clip {
            crate::trace::event(
                "audio",
                format!(
                    "SoundPool.load sound_id={id} rate={}Hz ch={} duration={}ms",
                    decoded.sample_rate,
                    decoded.channels,
                    decoded.duration_ms()
                ),
            );
            entry.clips.insert(id, decoded);
        }
        (id, entry.on_load_complete_listener.clone())
    };

    if let Some(listener) = listener {
        if let Some(listener_class) = call.value_class_descriptor(&listener).map(str::to_owned) {
            let method = DexMethodId {
                class_descriptor: listener_class.clone(),
                name: "onLoadComplete".to_owned(),
                proto: DexProto {
                    shorty: "VLII".to_owned(),
                    return_type: "V".to_owned(),
                    parameters: vec![
                        "Landroid/media/SoundPool;".to_owned(),
                        "I".to_owned(),
                        "I".to_owned(),
                    ],
                },
            };
            if let Some(resolved) = call
                .vm()
                .resolve_exact_method_in_class_hierarchy(&listener_class, &method)?
            {
                let args = [
                    listener,
                    receiver,
                    DexValue::Int(sound_id),
                    DexValue::Int(0),
                ];
                let _ = call
                    .vm()
                    .execute_method(None, &resolved, Some(&args), call.depth() + 1)?;
            }
        }
    }

    Ok(Some(DexExecutionResult::Int(sound_id)))
}

// cite: frameworks-base SoundPool.java#load
fn sound_pool_load_res(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, _, DexValue::Int(res_id), _]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let clip = resolve_raw_resource_slice(call, *res_id)?
        .and_then(|(slice, hint)| decode_clip_from_slice(slice, hint.as_deref()));
    finish_sound_pool_load(call, receiver, clip)
}

// cite: frameworks-base SoundPool.java#load
fn sound_pool_load_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, path_arg, _]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let clip = call
        .vm()
        .string_text(path_arg)
        .and_then(|path| resolve_path_slice(call, &path))
        .and_then(|(slice, hint)| decode_clip_from_slice(slice, hint.as_deref()));
    finish_sound_pool_load(call, receiver, clip)
}

// cite: frameworks-base SoundPool.java#load
fn sound_pool_load_afd(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, afd_arg, _]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let clip = resolve_asset_fd_slice(call, afd_arg)
        .and_then(|(slice, hint)| decode_clip_from_slice(slice, hint.as_deref()));
    finish_sound_pool_load(call, receiver, clip)
}

// cite: frameworks-base SoundPool.java#load
fn sound_pool_load_fd(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some((receiver, rest)) = args.split_first() else {
        return Ok(None);
    };
    let Some((fd_arg, tail)) = rest.split_first() else {
        return Ok(None);
    };
    let Some((_, long_args)) = tail.split_last() else {
        return Ok(None);
    };
    let Some((offset, length)) = unpack_two_longs(long_args) else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let clip = resolve_file_descriptor_slice(call, fd_arg, offset, length)
        .and_then(|(slice, hint)| decode_clip_from_slice(slice, hint.as_deref()));
    finish_sound_pool_load(call, receiver, clip)
}

// cite: frameworks-base SoundPool.java#play
fn sound_pool_play(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [receiver, DexValue::Int(sound_id), left_v, right_v, DexValue::Int(priority), DexValue::Int(loop_count), rate_v],
    ) = call.args()
    else {
        return Ok(None);
    };
    let left_vol = dex_value_as_f32(left_v, 1.0);
    let right_vol = dex_value_as_f32(right_v, 1.0);
    let rate = dex_value_as_f32(rate_v, 1.0);
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.sound_pools.entry(key).or_default();
    let Some(clip) = entry.clips.get(sound_id).cloned() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };

    prune_dead_streams(entry);
    let limit = entry.max_streams.max(1);
    while entry.streams.len() >= limit {
        let victim = entry
            .streams
            .iter()
            .filter(|(_, s)| s.priority <= *priority)
            .min_by_key(|(_, s)| (s.priority, s.order))
            .map(|(&sid, _)| sid);
        let Some(victim_sid) = victim else {
            return Ok(Some(DexExecutionResult::Int(0)));
        };
        if let Some(evicted) = entry.streams.remove(&victim_sid) {
            shared_audio_engine().remove_voice(evicted.voice_id);
        }
    }

    let stream_id = entry.next_stream_id.max(1);
    entry.next_stream_id = stream_id.saturating_add(1);
    let order = entry.next_play_order;
    entry.next_play_order = order.saturating_add(1);
    let voice_id = shared_audio_engine().spawn_clip(
        clip,
        entry.stream_type,
        left_vol,
        right_vol,
        *loop_count,
        rate,
        true,
        true,
    );
    crate::trace::event(
        "audio",
        format!(
            "SoundPool.play sound_id={sound_id} stream_id={stream_id} vol=({left_vol:.2},{right_vol:.2}) loop={loop_count} rate={rate:.2}"
        ),
    );
    entry.streams.insert(
        stream_id,
        SoundPoolStream {
            voice_id,
            priority: *priority,
            order,
            paused: false,
        },
    );
    Ok(Some(DexExecutionResult::Int(stream_id)))
}

// cite: frameworks-base SoundPool.java#pause
fn sound_pool_pause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.get_mut(&key) {
        if let Some(stream) = entry.streams.get_mut(stream_id) {
            stream.paused = true;
            shared_audio_engine().set_playing(stream.voice_id, false);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#resume
fn sound_pool_resume(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.get_mut(&key) {
        if let Some(stream) = entry.streams.get_mut(stream_id) {
            stream.paused = false;
            shared_audio_engine().set_playing(stream.voice_id, true);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#autoPause
fn sound_pool_auto_pause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.get_mut(&key) {
        prune_dead_streams(entry);
        entry.auto_paused_streams.clear();
        let engine = shared_audio_engine();
        for (&sid, stream) in &mut entry.streams {
            if !stream.paused && engine.is_playing(stream.voice_id) {
                stream.paused = true;
                engine.set_playing(stream.voice_id, false);
                entry.auto_paused_streams.push(sid);
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#autoResume
fn sound_pool_auto_resume(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.get_mut(&key) {
        prune_dead_streams(entry);
        let to_resume: Vec<i32> = entry.auto_paused_streams.drain(..).collect();
        let engine = shared_audio_engine();
        for sid in to_resume {
            if let Some(stream) = entry.streams.get_mut(&sid) {
                stream.paused = false;
                engine.set_playing(stream.voice_id, true);
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#stop
fn sound_pool_stop(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.get_mut(&key) {
        if let Some(stream) = entry.streams.remove(stream_id) {
            shared_audio_engine().remove_voice(stream.voice_id);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#unload
fn sound_pool_unload_bool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(sound_id)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let removed = call
        .audio_mut()
        .sound_pools
        .get_mut(&key)
        .and_then(|e| e.clips.remove(sound_id))
        .is_some();
    Ok(Some(DexExecutionResult::Int(i32::from(removed))))
}

// cite: frameworks-base SoundPool.java#unload
fn sound_pool_unload_void(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(sound_id)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.get_mut(&key) {
        entry.clips.remove(sound_id);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#setLoop
fn sound_pool_set_loop(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id), DexValue::Int(loop_count)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(stream) = call
        .audio()
        .sound_pools
        .get(&key)
        .and_then(|e| e.streams.get(stream_id))
    {
        shared_audio_engine().set_loop(stream.voice_id, *loop_count);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#setVolume
fn sound_pool_set_volume(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id), left_v, right_v]) = call.args() else {
        return Ok(None);
    };
    let left = dex_value_as_f32(left_v, 1.0);
    let right = dex_value_as_f32(right_v, 1.0);
    let key = call.value_identity_key(receiver);
    if let Some(stream) = call
        .audio()
        .sound_pools
        .get(&key)
        .and_then(|e| e.streams.get(stream_id))
    {
        shared_audio_engine().set_volume(stream.voice_id, left, right);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#setVolume
fn sound_pool_set_volume_single(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id), vol_v]) = call.args() else {
        return Ok(None);
    };
    let vol = dex_value_as_f32(vol_v, 1.0);
    let key = call.value_identity_key(receiver);
    if let Some(stream) = call
        .audio()
        .sound_pools
        .get(&key)
        .and_then(|e| e.streams.get(stream_id))
    {
        shared_audio_engine().set_volume(stream.voice_id, vol, vol);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#setRate
fn sound_pool_set_rate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id), rate_v]) = call.args() else {
        return Ok(None);
    };
    let rate = dex_value_as_f32(rate_v, 1.0);
    let key = call.value_identity_key(receiver);
    if let Some(stream) = call
        .audio()
        .sound_pools
        .get(&key)
        .and_then(|e| e.streams.get(stream_id))
    {
        shared_audio_engine().set_rate(stream.voice_id, rate);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#setPriority
fn sound_pool_set_priority(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_id), DexValue::Int(priority)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(stream) = call
        .audio_mut()
        .sound_pools
        .get_mut(&key)
        .and_then(|e| e.streams.get_mut(stream_id))
    {
        stream.priority = *priority;
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SoundPool.java#release
fn sound_pool_release(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().sound_pools.remove(&key) {
        let engine = shared_audio_engine();
        for stream in entry.streams.values() {
            engine.remove_voice(stream.voice_id);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}
