use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
    ACC_STATIC,
};

// cite: frameworks-base GestureStore.java#GestureStore, load
// cite: frameworks-base GestureOverlayView.java#GestureOverlayView, setGestureStrokeType, setEventsInterceptionEnabled, setGestureVisible, addOnGesturePerformedListener, OnGesturePerformedListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/gesture/GestureStore;",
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
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "load",
                proto: "(Ljava/io/InputStream;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "load",
                proto: "(Ljava/io/InputStream;Z)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/gesture/GestureOverlayView;",
        superclass: Some("Landroid/widget/FrameLayout;"),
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
                name: "setGestureStrokeType",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setEventsInterceptionEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setGestureVisible",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addOnGesturePerformedListener",
                proto: "(Landroid/gesture/GestureOverlayView$OnGesturePerformedListener;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/gesture/GestureOverlayView$OnGesturePerformedListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}
