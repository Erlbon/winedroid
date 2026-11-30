use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Animator.java#Animator, AnimatorListener, AnimatorPauseListener
// cite: frameworks-base AnimatorListenerAdapter.java#AnimatorListenerAdapter
// cite: frameworks-base LayoutTransition.java#LayoutTransition
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/animation/Animator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/Animator$AnimatorListener;",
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
        descriptor: "Landroid/animation/Animator$AnimatorPauseListener;",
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
        descriptor: "Landroid/animation/AnimatorListenerAdapter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/animation/Animator$AnimatorListener;",
            "Landroid/animation/Animator$AnimatorPauseListener;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AnimatorListenerAdapter.java#AnimatorListenerAdapter
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/LayoutTransition;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base LayoutTransition.java#LayoutTransition
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base LayoutTransition.java#disableTransitionType
            MethodSpec {
                name: "disableTransitionType",
                proto: "(I)V",
                handler: disable_transition_type,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn disable_transition_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(transition_type) = args[1] else {
        return Ok(None);
    };
    if !(0..=4).contains(&transition_type) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
