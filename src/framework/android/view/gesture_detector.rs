use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base GestureDetector.java#GestureDetector, OnGestureListener, OnDoubleTapListener, OnContextClickListener, SimpleOnGestureListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/GestureDetector;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base GestureDetector.java#GestureDetector
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;Landroid/os/Handler;)V",
                handler: noop_void,
            },
            // cite: frameworks-base GestureDetector.java#setIsLongpressEnabled
            MethodSpec {
                name: "setIsLongpressEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            // cite: frameworks-base GestureDetector.java#onTouchEvent
            MethodSpec {
                name: "onTouchEvent",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/GestureDetector$OnGestureListener;",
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
        descriptor: "Landroid/view/GestureDetector$OnDoubleTapListener;",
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
        descriptor: "Landroid/view/GestureDetector$OnContextClickListener;",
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
        descriptor: "Landroid/view/GestureDetector$SimpleOnGestureListener;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/view/GestureDetector$OnGestureListener;",
            "Landroid/view/GestureDetector$OnDoubleTapListener;",
            "Landroid/view/GestureDetector$OnContextClickListener;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base GestureDetector.java#SimpleOnGestureListener
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}
