use std::rc::Rc;

use crate::dex::{DexFieldId, DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
    ACC_STATIC,
};

pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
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
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setUsage",
                proto: "(I)Landroid/media/AudioAttributes$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setContentType",
                proto: "(I)Landroid/media/AudioAttributes$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setFlags",
                proto: "(I)Landroid/media/AudioAttributes$Builder;",
                handler: return_self,
            },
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
        static_fields: &[],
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
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setEncoding",
                proto: "(I)Landroid/media/AudioFormat$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setSampleRate",
                proto: "(I)Landroid/media/AudioFormat$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setChannelMask",
                proto: "(I)Landroid/media/AudioFormat$Builder;",
                handler: return_self,
            },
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
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setAudioAttributes",
                proto: "(Landroid/media/AudioAttributes;)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setAudioFormat",
                proto: "(Landroid/media/AudioFormat;)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setBufferSizeInBytes",
                proto: "(I)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setTransferMode",
                proto: "(I)Landroid/media/AudioTrack$Builder;",
                handler: return_self,
            },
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
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "write",
                proto: "([SII)I",
                handler: audio_track_write,
            },
            MethodSpec {
                name: "play",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "stop",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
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
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setMaxStreams",
                proto: "(I)Landroid/media/SoundPool$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "setAudioAttributes",
                proto: "(Landroid/media/AudioAttributes;)Landroid/media/SoundPool$Builder;",
                handler: return_self,
            },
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
            MethodSpec {
                name: "<init>",
                proto: "(III)V",
                handler: sound_pool_init,
            },
            MethodSpec {
                name: "load",
                proto: "(Landroid/content/Context;II)I",
                handler: sound_pool_load,
            },
            MethodSpec {
                name: "load",
                proto: "(Ljava/lang/String;I)I",
                handler: sound_pool_load,
            },
            MethodSpec {
                name: "load",
                proto: "(Landroid/content/res/AssetFileDescriptor;I)I",
                handler: sound_pool_load,
            },
            MethodSpec {
                name: "load",
                proto: "(Ljava/io/FileDescriptor;JJI)I",
                handler: sound_pool_load,
            },
            MethodSpec {
                name: "play",
                proto: "(IFFIIF)I",
                handler: return_one,
            },
            MethodSpec {
                name: "pause",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "resume",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "autoPause",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "autoResume",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "stop",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unload",
                proto: "(I)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "unload",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setLoop",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setVolume",
                proto: "(IFF)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setRate",
                proto: "(IF)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setPriority",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setOnLoadCompleteListener",
                proto: "(Landroid/media/SoundPool$OnLoadCompleteListener;)V",
                handler: sound_pool_set_on_load_complete_listener,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call.arg(0).cloned().map(DexExecutionResult::Value))
}

fn build_audio_attributes(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/media/AudioAttributes;:default"),
    ))))
}

fn build_audio_format(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/media/AudioFormat;:default"),
    ))))
}

fn build_audio_track(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/media/AudioTrack;:default"),
    ))))
}

fn audio_track_write(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_, _, _, DexValue::Int(size_in_shorts)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int((*size_in_shorts).max(0))))
}

fn build_sound_pool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let pool = call.alloc_object("Landroid/media/SoundPool;");
    call.write_field(&pool, &sound_pool_next_id_field(), DexValue::Int(1));
    Ok(Some(DexExecutionResult::Value(pool)))
}

fn sound_pool_next_id_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/media/SoundPool;".to_owned(),
        name: "mNextSoundId".to_owned(),
        type_descriptor: "I".to_owned(),
    }
}

fn sound_pool_listener_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/media/SoundPool;".to_owned(),
        name: "mOnLoadCompleteListener".to_owned(),
        type_descriptor: "Landroid/media/SoundPool$OnLoadCompleteListener;".to_owned(),
    }
}

fn sound_pool_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    call.write_field(&receiver, &sound_pool_next_id_field(), DexValue::Int(1));
    Ok(Some(DexExecutionResult::Void))
}

fn sound_pool_set_on_load_complete_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let Some(listener) = call.arg(1).cloned() else {
        return Ok(None);
    };
    call.write_field(&receiver, &sound_pool_listener_field(), listener);
    Ok(Some(DexExecutionResult::Void))
}

fn sound_pool_load(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let sound_id = match call.read_field(&receiver, &sound_pool_next_id_field()) {
        Some(DexValue::Int(next)) if next > 0 => next,
        _ => 1,
    };
    call.write_field(
        &receiver,
        &sound_pool_next_id_field(),
        DexValue::Int(sound_id.saturating_add(1)),
    );

    if let Some(listener) = call.read_field(&receiver, &sound_pool_listener_field()) {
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
