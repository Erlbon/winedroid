use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, InstanceFieldSpec, MethodSpec,
    ACC_PUBLIC,
};

// cite: frameworks-base FrameLayout.java#FrameLayout, LayoutParams
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/FrameLayout;",
        superclass: Some("Landroid/view/ViewGroup;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base FrameLayout.java#FrameLayout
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
            // cite: frameworks-base FrameLayout.java#setForegroundGravity
            MethodSpec {
                name: "setForegroundGravity",
                proto: "(I)V",
                handler: set_foreground_gravity,
            },
            // cite: frameworks-base FrameLayout.java#shouldDelayChildPressedState
            MethodSpec {
                name: "shouldDelayChildPressedState",
                proto: "()Z",
                handler: should_delay_child_pressed_state,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/FrameLayout$LayoutParams;",
        superclass: Some("Landroid/view/ViewGroup$MarginLayoutParams;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            // cite: frameworks-base FrameLayout.java#LayoutParams, gravity, UNSPECIFIED_GRAVITY
            InstanceFieldSpec {
                name: "gravity",
                type_descriptor: "I",
                default: default_unspecified_gravity,
                writable: true,
            },
        ],
        methods: &[
            // cite: frameworks-base FrameLayout.java#LayoutParams
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: layout_params_init_size,
            },
            MethodSpec {
                name: "<init>",
                proto: "(III)V",
                handler: layout_params_init_size_gravity,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/ViewGroup$LayoutParams;)V",
                handler: layout_params_init_copy,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/ViewGroup$MarginLayoutParams;)V",
                handler: layout_params_init_copy,
            },
        ],
    },
];

fn default_unspecified_gravity(
    _ctx: &FrameworkFieldContext<'_>,
    _receiver: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::Int(-1))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn set_foreground_gravity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/widget/FrameLayout;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "foregroundGravity".to_owned(),
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(invocation, &field)
        .map(|()| DexExecutionResult::Void))
}

fn should_delay_child_pressed_state(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

// cite: frameworks-base FrameLayout.java#LayoutParams
fn layout_params_init_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_group_layout_params_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base FrameLayout.java#LayoutParams
fn layout_params_init_size_gravity(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(width), DexValue::Int(height), DexValue::Int(gravity)]) =
        call.args()
    else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    call.write_field(
        receiver,
        &DexFieldId {
            class_descriptor: "Landroid/view/ViewGroup$LayoutParams;".to_owned(),
            type_descriptor: "I".to_owned(),
            name: "width".to_owned(),
        },
        DexValue::Int(*width),
    );
    call.write_field(
        receiver,
        &DexFieldId {
            class_descriptor: "Landroid/view/ViewGroup$LayoutParams;".to_owned(),
            type_descriptor: "I".to_owned(),
            name: "height".to_owned(),
        },
        DexValue::Int(*height),
    );
    call.write_field(
        receiver,
        &DexFieldId {
            class_descriptor: "Landroid/widget/FrameLayout$LayoutParams;".to_owned(),
            type_descriptor: "I".to_owned(),
            name: "gravity".to_owned(),
        },
        DexValue::Int(*gravity),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base FrameLayout.java#LayoutParams
fn layout_params_init_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, source]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    for (owner, name) in [
        ("Landroid/view/ViewGroup$LayoutParams;", "width"),
        ("Landroid/view/ViewGroup$LayoutParams;", "height"),
        ("Landroid/view/ViewGroup$MarginLayoutParams;", "leftMargin"),
        ("Landroid/view/ViewGroup$MarginLayoutParams;", "topMargin"),
        ("Landroid/view/ViewGroup$MarginLayoutParams;", "rightMargin"),
        (
            "Landroid/view/ViewGroup$MarginLayoutParams;",
            "bottomMargin",
        ),
        ("Landroid/widget/FrameLayout$LayoutParams;", "gravity"),
    ] {
        let field = DexFieldId {
            class_descriptor: owner.to_owned(),
            type_descriptor: "I".to_owned(),
            name: name.to_owned(),
        };
        if let Some(value) = call.read_field(source, &field) {
            call.write_field(receiver, &field, value);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}
