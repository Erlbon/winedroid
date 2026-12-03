use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Button.java#Button
// cite: frameworks-base Space.java#Space
// cite: frameworks-base Toolbar.java#Toolbar
// cite: frameworks-base OverScroller.java#OverScroller
// cite: frameworks-base EdgeEffect.java#EdgeEffect
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Button;",
        superclass: Some("Landroid/widget/TextView;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Button.java#Button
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
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Space;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Space.java#Space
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
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Toolbar;",
        superclass: Some("Landroid/view/ViewGroup;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Toolbar.java#Toolbar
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
            // cite: frameworks-base Toolbar.java#setNavigationIcon
            MethodSpec {
                name: "setNavigationIcon",
                proto: "(I)V",
                handler: toolbar_set_navigation_icon,
            },
            MethodSpec {
                name: "setNavigationIcon",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: toolbar_set_navigation_icon,
            },
            // cite: frameworks-base Toolbar.java#setNavigationOnClickListener
            MethodSpec {
                name: "setNavigationOnClickListener",
                proto: "(Landroid/view/View$OnClickListener;)V",
                handler: toolbar_set_navigation_on_click_listener,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/OverScroller;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base OverScroller.java#OverScroller
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/animation/Interpolator;)V",
                handler: noop_void,
            },
            // cite: frameworks-base OverScroller.java#abortAnimation
            MethodSpec {
                name: "abortAnimation",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/EdgeEffect;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base EdgeEffect.java#EdgeEffect, setColor, getColor, setSize, isFinished, finish, getDistance, onPull, onPullDistance, onRelease, onAbsorb, draw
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
                name: "setColor",
                proto: "(I)V",
                handler: edge_effect_set_color,
            },
            MethodSpec {
                name: "getColor",
                proto: "()I",
                handler: edge_effect_get_color,
            },
            MethodSpec {
                name: "setSize",
                proto: "(II)V",
                handler: edge_effect_set_size,
            },
            MethodSpec {
                name: "isFinished",
                proto: "()Z",
                handler: edge_effect_is_finished,
            },
            MethodSpec {
                name: "finish",
                proto: "()V",
                handler: edge_effect_finish,
            },
            MethodSpec {
                name: "getDistance",
                proto: "()F",
                handler: edge_effect_get_distance,
            },
            MethodSpec {
                name: "onPull",
                proto: "(F)V",
                handler: edge_effect_on_pull,
            },
            MethodSpec {
                name: "onPull",
                proto: "(FF)V",
                handler: edge_effect_on_pull,
            },
            MethodSpec {
                name: "onPullDistance",
                proto: "(FF)F",
                handler: edge_effect_on_pull_distance,
            },
            MethodSpec {
                name: "onRelease",
                proto: "()V",
                handler: edge_effect_finish,
            },
            MethodSpec {
                name: "onAbsorb",
                proto: "(I)V",
                handler: edge_effect_on_absorb,
            },
            MethodSpec {
                name: "draw",
                proto: "(Landroid/graphics/Canvas;)Z",
                handler: edge_effect_draw,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn toolbar_set_navigation_icon(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_toolbar_navigation_icon(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn toolbar_set_navigation_on_click_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().write_view_click_listener(invocation).is_none() {
        return Ok(None);
    }
    if let Some(listener) = invocation.arguments.get(1) {
        call.app_mut().action_bar_nav_click = Some(listener.clone());
    }
    Ok(Some(DexExecutionResult::Void))
}

fn edge_effect_field(name: &str, ty: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/EdgeEffect;".to_owned(),
        type_descriptor: ty.to_owned(),
        name: name.to_owned(),
    }
}

fn decode_edge_float(value: &DexValue) -> Option<f32> {
    match value {
        DexValue::Float(v) => Some(*v),
        DexValue::Int(bits) => Some(f32::from_bits(*bits as u32)),
        _ => None,
    }
}

fn read_edge_distance(call: &FrameworkCall<'_>, receiver: &DexValue) -> f32 {
    match call.read_field(receiver, &edge_effect_field("mDistance", "F")) {
        Some(DexValue::Float(v)) => v,
        Some(DexValue::Int(bits)) => f32::from_bits(bits as u32),
        _ => 0.0,
    }
}

fn edge_effect_set_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(color) = args[1] else {
        return Ok(None);
    };
    call.write_field(
        &args[0],
        &edge_effect_field("mColor", "I"),
        DexValue::Int(color),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn edge_effect_get_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let color = match call.read_field(receiver, &edge_effect_field("mColor", "I")) {
        Some(DexValue::Int(c)) => c,
        _ => 0x3366_6666,
    };
    Ok(Some(DexExecutionResult::Int(color)))
}

fn edge_effect_set_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 {
        return Ok(None);
    }
    let (DexValue::Int(w), DexValue::Int(h)) = (&args[1], &args[2]) else {
        return Ok(None);
    };
    call.write_field(
        &args[0],
        &edge_effect_field("mWidth", "I"),
        DexValue::Int(*w),
    );
    call.write_field(
        &args[0],
        &edge_effect_field("mHeight", "I"),
        DexValue::Int(*h),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn edge_effect_is_finished(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let state = match call.read_field(receiver, &edge_effect_field("mState", "I")) {
        Some(DexValue::Int(s)) => s,
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Int(i32::from(state == 0))))
}

fn edge_effect_finish(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    call.write_field(
        &receiver,
        &edge_effect_field("mState", "I"),
        DexValue::Int(0),
    );
    call.write_field(
        &receiver,
        &edge_effect_field("mDistance", "F"),
        DexValue::Float(0.0),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn edge_effect_get_distance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(
        read_edge_distance(call, receiver),
    ))))
}

fn edge_effect_on_pull(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() < 2 {
        return Ok(None);
    }
    let Some(delta) = decode_edge_float(&args[1]) else {
        return Ok(None);
    };
    let current = read_edge_distance(call, &args[0]);
    let next = (current + delta).clamp(0.0, 1.0);
    let receiver = args[0].clone();
    call.write_field(
        &receiver,
        &edge_effect_field("mDistance", "F"),
        DexValue::Float(next),
    );
    call.write_field(
        &receiver,
        &edge_effect_field("mState", "I"),
        DexValue::Int(i32::from(next > 0.0)),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn edge_effect_on_pull_distance(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 {
        return Ok(None);
    }
    let Some(delta) = decode_edge_float(&args[1]) else {
        return Ok(None);
    };
    let current = read_edge_distance(call, &args[0]);
    let next = (current + delta).clamp(0.0, 1.0);
    let consumed = next - current;
    let receiver = args[0].clone();
    call.write_field(
        &receiver,
        &edge_effect_field("mDistance", "F"),
        DexValue::Float(next),
    );
    call.write_field(
        &receiver,
        &edge_effect_field("mState", "I"),
        DexValue::Int(i32::from(next > 0.0)),
    );
    Ok(Some(DexExecutionResult::Value(DexValue::Float(consumed))))
}

fn edge_effect_on_absorb(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let receiver = args[0].clone();
    call.write_field(
        &receiver,
        &edge_effect_field("mState", "I"),
        DexValue::Int(0),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn edge_effect_draw(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(0)))
}
