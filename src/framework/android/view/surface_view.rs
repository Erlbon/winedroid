use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base SurfaceView.java#SurfaceView, getHolder, setZOrderOnTop, setZOrderMediaOverlay
// cite: frameworks-base SurfaceHolder.java#SurfaceHolder, Callback, Callback2, addCallback, removeCallback, setFormat, getSurface
// cite: frameworks-base Surface.java#Surface, isValid, release
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceView;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getHolder",
                proto: "()Landroid/view/SurfaceHolder;",
                handler: get_holder,
            },
            MethodSpec {
                name: "setZOrderOnTop",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setZOrderMediaOverlay",
                proto: "(Z)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "addCallback",
                proto: "(Landroid/view/SurfaceHolder$Callback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "removeCallback",
                proto: "(Landroid/view/SurfaceHolder$Callback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setFormat",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setFixedSize",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSizeFromLayout",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setType",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setKeepScreenOn",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getSurface",
                proto: "()Landroid/view/Surface;",
                handler: get_surface,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder$Callback;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder$Callback2;",
        superclass: None,
        interfaces: &["Landroid/view/SurfaceHolder$Callback;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/Surface;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "isValid",
                proto: "()Z",
                handler: return_true,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_true(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn get_holder(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let key = call
        .arg(0)
        .map(|v| call.value_identity_key(v))
        .unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/SurfaceHolder;:{key}")),
    ))))
}

fn get_surface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let key = call
        .arg(0)
        .map(|v| call.value_identity_key(v))
        .unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/Surface;:{key}")),
    ))))
}
