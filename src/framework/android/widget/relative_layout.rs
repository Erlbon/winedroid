use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base RelativeLayout.java#RelativeLayout, LayoutParams
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/RelativeLayout;",
        superclass: Some("Landroid/view/ViewGroup;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base RelativeLayout.java#RelativeLayout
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
            // cite: frameworks-base RelativeLayout.java#setGravity
            MethodSpec {
                name: "setGravity",
                proto: "(I)V",
                handler: set_gravity,
            },
            // cite: frameworks-base RelativeLayout.java#shouldDelayChildPressedState
            MethodSpec {
                name: "shouldDelayChildPressedState",
                proto: "()Z",
                handler: should_delay_child_pressed_state,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/RelativeLayout$LayoutParams;",
        superclass: Some("Landroid/view/ViewGroup$MarginLayoutParams;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base RelativeLayout.java#LayoutParams
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: layout_params_init_size,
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
            // cite: frameworks-base RelativeLayout.java#addRule
            MethodSpec {
                name: "addRule",
                proto: "(I)V",
                handler: add_rule_true,
            },
            MethodSpec {
                name: "addRule",
                proto: "(II)V",
                handler: add_rule,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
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

fn layout_params_init_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_group_layout_params_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base RelativeLayout.java#setGravity
fn set_gravity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/widget/RelativeLayout;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "gravity".to_owned(),
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(invocation, &field)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base RelativeLayout.java#LayoutParams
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

// cite: frameworks-base RelativeLayout.java#addRule, TRUE
fn add_rule_true(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(verb)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let key = call.value_identity_key(receiver);
    call.view_mut()
        .relative_layout_rules
        .insert((key, *verb), -1);
    Ok(Some(DexExecutionResult::Void))
}

fn add_rule(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: frameworks-base RelativeLayout.java#addRule
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(verb) = args[1] else {
        return Ok(None);
    };
    let DexValue::Int(subject) = args[2] else {
        return Ok(None);
    };
    let key = call.value_identity_key(&args[0]);
    call.view_mut()
        .relative_layout_rules
        .insert((key, verb), subject);
    Ok(Some(DexExecutionResult::Void))
}
