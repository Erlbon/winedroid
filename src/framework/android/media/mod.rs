use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC, ACC_STATIC};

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
                handler: noop_void,
            },
            MethodSpec {
                name: "load",
                proto: "(Landroid/content/Context;II)I",
                handler: return_one,
            },
            MethodSpec {
                name: "load",
                proto: "(Ljava/lang/String;I)I",
                handler: return_one,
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
                name: "stop",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unload",
                proto: "(I)V",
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
                handler: noop_void,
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

fn build_sound_pool(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/media/SoundPool;:default"),
    ))))
}
