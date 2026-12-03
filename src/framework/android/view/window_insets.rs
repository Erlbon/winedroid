use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, FrameworkNewInstanceKind, MethodSpec,
    StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base WindowInsets.java#WindowInsets, CONSUMED, Builder, Type
// cite: frameworks-base WindowInsetsAnimation.java#WindowInsetsAnimation, Callback
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsets;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base WindowInsets.java#CONSUMED
            StaticFieldSpec {
                name: "CONSUMED",
                type_descriptor: "Landroid/view/WindowInsets;",
                value: StaticFieldValue::Dynamic(window_insets_consumed),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsets.java#isVisible, getInsets, getInsetsIgnoringVisibility, getSystemWindowInsets, getSystemWindowInsetLeft, getSystemWindowInsetTop, getSystemWindowInsetRight, getSystemWindowInsetBottom, hasSystemWindowInsets, isConsumed, consumeSystemWindowInsets, inset, getDisplayCutout
            MethodSpec {
                name: "isVisible",
                proto: "(I)Z",
                handler: is_visible,
            },
            MethodSpec {
                name: "getInsets",
                proto: "(I)Landroid/graphics/Insets;",
                handler: get_insets,
            },
            MethodSpec {
                name: "getInsetsIgnoringVisibility",
                proto: "(I)Landroid/graphics/Insets;",
                handler: get_insets_ignoring_visibility,
            },
            MethodSpec {
                name: "getSystemWindowInsets",
                proto: "()Landroid/graphics/Insets;",
                handler: get_system_window_insets,
            },
            MethodSpec {
                name: "getSystemWindowInsetLeft",
                proto: "()I",
                handler: get_system_window_inset_side,
            },
            MethodSpec {
                name: "getSystemWindowInsetTop",
                proto: "()I",
                handler: get_system_window_inset_side,
            },
            MethodSpec {
                name: "getSystemWindowInsetRight",
                proto: "()I",
                handler: get_system_window_inset_side,
            },
            MethodSpec {
                name: "getSystemWindowInsetBottom",
                proto: "()I",
                handler: get_system_window_inset_side,
            },
            MethodSpec {
                name: "hasSystemWindowInsets",
                proto: "()Z",
                handler: has_system_window_insets,
            },
            MethodSpec {
                name: "isConsumed",
                proto: "()Z",
                handler: is_consumed,
            },
            MethodSpec {
                name: "consumeSystemWindowInsets",
                proto: "()Landroid/view/WindowInsets;",
                handler: consume_system_window_insets,
            },
            MethodSpec {
                name: "inset",
                proto: "(IIII)Landroid/view/WindowInsets;",
                handler: inset_rect,
            },
            MethodSpec {
                name: "getDisplayCutout",
                proto: "()Landroid/view/DisplayCutout;",
                handler: return_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsets$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsets.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/WindowInsets;)V",
                handler: builder_init_copy,
            },
            // cite: frameworks-base WindowInsets.java#build, setSystemWindowInsets, setInsets, setInsetsIgnoringVisibility, setVisible
            MethodSpec {
                name: "build",
                proto: "()Landroid/view/WindowInsets;",
                handler: builder_build,
            },
            MethodSpec {
                name: "setSystemWindowInsets",
                proto: "(Landroid/graphics/Insets;)Landroid/view/WindowInsets$Builder;",
                handler: builder_set_system_window_insets,
            },
            MethodSpec {
                name: "setInsets",
                proto: "(ILandroid/graphics/Insets;)Landroid/view/WindowInsets$Builder;",
                handler: builder_set_insets,
            },
            MethodSpec {
                name: "setInsetsIgnoringVisibility",
                proto: "(ILandroid/graphics/Insets;)Landroid/view/WindowInsets$Builder;",
                handler: builder_set_insets,
            },
            MethodSpec {
                name: "setVisible",
                proto: "(IZ)Landroid/view/WindowInsets$Builder;",
                handler: builder_set_visible,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsets$Type;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsets.java#statusBars, navigationBars, captionBar, ime, systemGestures, mandatorySystemGestures, tappableElement, displayCutout, systemOverlays, systemBars
            MethodSpec {
                name: "statusBars",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "navigationBars",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "captionBar",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "ime",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "systemGestures",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "mandatorySystemGestures",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "tappableElement",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "displayCutout",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "systemOverlays",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "systemBars",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "all",
                proto: "()I",
                handler: type_mask,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsetsAnimation;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsetsAnimation$Callback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsetsAnimation.java#Callback
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: callback_init,
            },
            // cite: frameworks-base WindowInsetsAnimation.java#getDispatchMode
            MethodSpec {
                name: "getDispatchMode",
                proto: "()I",
                handler: callback_get_dispatch_mode,
            },
        ],
    },
];

fn window_insets_consumed(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/view/WindowInsets;.CONSUMED",
    )))
}

fn dispatch_mode_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/WindowInsetsAnimation$Callback;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mDispatchMode".to_owned(),
    }
}

fn insets_int_field(name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/Insets;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: name.to_owned(),
    }
}

fn window_insets_system_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/WindowInsets;".to_owned(),
        type_descriptor: "Landroid/graphics/Insets;".to_owned(),
        name: "systemWindowInsets".to_owned(),
    }
}

fn window_insets_type_field(type_mask: i32) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/WindowInsets;".to_owned(),
        type_descriptor: "Landroid/graphics/Insets;".to_owned(),
        name: format!("typeInsets_{type_mask}"),
    }
}

fn window_insets_hidden_mask_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/WindowInsets;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "hiddenMask".to_owned(),
    }
}

fn alloc_insets(call: &mut FrameworkCall<'_>, l: i32, t: i32, r: i32, b: i32) -> DexValue {
    let insets = call.alloc_object("Landroid/graphics/Insets;");
    for (name, value) in [("left", l), ("top", t), ("right", r), ("bottom", b)] {
        call.write_field(&insets, &insets_int_field(name), DexValue::Int(value));
    }
    insets
}

fn read_insets_coords(call: &FrameworkCall<'_>, insets: &DexValue) -> (i32, i32, i32, i32) {
    let read_side = |name: &str| match call.read_field(insets, &insets_int_field(name)) {
        Some(DexValue::Int(v)) => v,
        _ => 0,
    };
    (
        read_side("left"),
        read_side("top"),
        read_side("right"),
        read_side("bottom"),
    )
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base WindowInsets.java#isVisible
fn is_visible(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(type_mask) = args[1] else {
        return Ok(None);
    };
    const IME: i32 = 8;
    let window_hidden = call.vm().framework().window.borrow().hidden_insets_types;
    let instance_hidden = match call.read_field(&args[0], &window_insets_hidden_mask_field()) {
        Some(DexValue::Int(mask)) => mask,
        _ => 0,
    };
    let hidden = window_hidden | instance_hidden;
    let visible = type_mask != IME && (type_mask & hidden) == 0;
    Ok(Some(DexExecutionResult::Int(i32::from(visible))))
}

// cite: frameworks-base WindowInsets.java#getInsets
fn get_insets(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(type_mask) = args[1] else {
        return Ok(None);
    };
    let window_hidden = call.vm().framework().window.borrow().hidden_insets_types;
    if (type_mask & window_hidden) == type_mask && type_mask != 0 {
        return Ok(Some(DexExecutionResult::Value(alloc_insets(
            call, 0, 0, 0, 0,
        ))));
    }
    if let Some(stored) = call.read_field(&args[0], &window_insets_type_field(type_mask)) {
        if call.value_is_object_like(&stored) {
            return Ok(Some(DexExecutionResult::Value(stored)));
        }
    }
    const SYSTEM_BARS: i32 = 1 | 2 | 4;
    if (type_mask & SYSTEM_BARS) != 0 {
        if let Some(stored) = call.read_field(&args[0], &window_insets_system_field()) {
            if call.value_is_object_like(&stored) {
                return Ok(Some(DexExecutionResult::Value(stored)));
            }
        }
    }
    Ok(Some(DexExecutionResult::Value(alloc_insets(
        call, 0, 0, 0, 0,
    ))))
}

// cite: frameworks-base WindowInsets.java#getInsetsIgnoringVisibility
fn get_insets_ignoring_visibility(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(type_mask) = args[1] else {
        return Ok(None);
    };
    if let Some(stored) = call.read_field(&args[0], &window_insets_type_field(type_mask)) {
        if call.value_is_object_like(&stored) {
            return Ok(Some(DexExecutionResult::Value(stored)));
        }
    }
    if let Some(stored) = call.read_field(&args[0], &window_insets_system_field()) {
        if call.value_is_object_like(&stored) {
            return Ok(Some(DexExecutionResult::Value(stored)));
        }
    }
    Ok(Some(DexExecutionResult::Value(alloc_insets(
        call, 0, 0, 0, 0,
    ))))
}

// cite: frameworks-base WindowInsets.java#getSystemWindowInsets
fn get_system_window_insets(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    if let Some(stored) = call.read_field(&args[0], &window_insets_system_field()) {
        if call.value_is_object_like(&stored) {
            return Ok(Some(DexExecutionResult::Value(stored)));
        }
    }
    Ok(Some(DexExecutionResult::Value(alloc_insets(
        call, 0, 0, 0, 0,
    ))))
}

// cite: frameworks-base WindowInsets.java#getSystemWindowInsetLeft, getSystemWindowInsetTop, getSystemWindowInsetRight, getSystemWindowInsetBottom
fn get_system_window_inset_side(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let (l, t, r, b) = call
        .read_field(&args[0], &window_insets_system_field())
        .filter(|v| call.value_is_object_like(v))
        .map(|v| read_insets_coords(call, &v))
        .unwrap_or((0, 0, 0, 0));
    let val = match call.method().name.as_str() {
        "getSystemWindowInsetLeft" => l,
        "getSystemWindowInsetTop" => t,
        "getSystemWindowInsetRight" => r,
        "getSystemWindowInsetBottom" => b,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(val)))
}

// cite: frameworks-base WindowInsets.java#hasSystemWindowInsets
fn has_system_window_insets(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let (l, t, r, b) = call
        .read_field(&args[0], &window_insets_system_field())
        .filter(|v| call.value_is_object_like(v))
        .map(|v| read_insets_coords(call, &v))
        .unwrap_or((0, 0, 0, 0));
    Ok(Some(DexExecutionResult::Int(i32::from(
        l != 0 || t != 0 || r != 0 || b != 0,
    ))))
}

// cite: frameworks-base WindowInsets.java#isConsumed
fn is_consumed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    if matches!(&args[0], DexValue::Reference(r) if r.as_ref() == "Landroid/view/WindowInsets;.CONSUMED")
    {
        return Ok(Some(DexExecutionResult::Int(1)));
    }
    let (l, t, r, b) = call
        .read_field(&args[0], &window_insets_system_field())
        .filter(|v| call.value_is_object_like(v))
        .map(|v| read_insets_coords(call, &v))
        .unwrap_or((0, 0, 0, 0));
    Ok(Some(DexExecutionResult::Int(i32::from(
        l == 0 && t == 0 && r == 0 && b == 0,
    ))))
}

// cite: frameworks-base WindowInsets.java#consumeSystemWindowInsets
fn consume_system_window_insets(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/WindowInsets;.CONSUMED"),
    ))))
}

// cite: frameworks-base WindowInsets.java#inset
fn inset_rect(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 5 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let (DexValue::Int(il), DexValue::Int(it), DexValue::Int(ir), DexValue::Int(ib)) =
        (&args[1], &args[2], &args[3], &args[4])
    else {
        return Ok(None);
    };
    let (l, t, r, b) = call
        .read_field(&args[0], &window_insets_system_field())
        .filter(|v| call.value_is_object_like(v))
        .map(|v| read_insets_coords(call, &v))
        .unwrap_or((0, 0, 0, 0));
    let out = call.alloc_object("Landroid/view/WindowInsets;");
    let next_insets = alloc_insets(
        call,
        (l - il).max(0),
        (t - it).max(0),
        (r - ir).max(0),
        (b - ib).max(0),
    );
    call.write_field(&out, &window_insets_system_field(), next_insets);
    Ok(Some(DexExecutionResult::Value(out)))
}

fn builder_init_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    if call.value_is_object_like(&args[1]) {
        if let Some(sys) = call.read_field(&args[1], &window_insets_system_field()) {
            call.write_field(&args[0], &window_insets_system_field(), sys);
        }
        if let Some(hidden) = call.read_field(&args[1], &window_insets_hidden_mask_field()) {
            call.write_field(&args[0], &window_insets_hidden_mask_field(), hidden);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn builder_build(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let key = call.value_identity_key(&args[0]);
    let built = DexValue::Reference(Rc::from(format!(
        "Landroid/view/WindowInsets;:builder:{key}"
    )));
    let builder_sys_field = DexFieldId {
        class_descriptor: "Landroid/view/WindowInsets$Builder;".to_owned(),
        type_descriptor: "Landroid/graphics/Insets;".to_owned(),
        name: "systemWindowInsets".to_owned(),
    };
    if let Some(sys) = call
        .read_field(&args[0], &builder_sys_field)
        .or_else(|| call.read_field(&args[0], &window_insets_system_field()))
    {
        call.write_field(&built, &window_insets_system_field(), sys);
    }
    if let Some(hidden) = call.read_field(&args[0], &window_insets_hidden_mask_field()) {
        call.write_field(&built, &window_insets_hidden_mask_field(), hidden);
    }
    for mask in [1, 2, 4, 8, 16, 32, 64, 128, 512, 1 | 2 | 4] {
        let field = window_insets_type_field(mask);
        if let Some(insets) = call.read_field(&args[0], &field) {
            call.write_field(&built, &field, insets);
        }
    }
    Ok(Some(DexExecutionResult::Value(built)))
}

fn builder_set_system_window_insets(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !matches!(args[0], DexValue::Object(_) | DexValue::Reference(_))
        || !matches!(args[1], DexValue::Object(_) | DexValue::Reference(_))
    {
        return Ok(None);
    }
    let field = DexFieldId {
        class_descriptor: "Landroid/view/WindowInsets$Builder;".to_owned(),
        type_descriptor: "Landroid/graphics/Insets;".to_owned(),
        name: "systemWindowInsets".to_owned(),
    };
    call.write_field(&args[0], &field, args[1].clone());
    call.write_field(&args[0], &window_insets_system_field(), args[1].clone());
    Ok(Some(DexExecutionResult::Value(args[0].clone())))
}

// cite: frameworks-base WindowInsets.java#setInsets, setInsetsIgnoringVisibility
fn builder_set_insets(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[2])
    {
        return Ok(None);
    }
    let DexValue::Int(type_mask) = args[1] else {
        return Ok(None);
    };
    call.write_field(
        &args[0],
        &window_insets_type_field(type_mask),
        args[2].clone(),
    );
    const SYSTEM_BARS: i32 = 1 | 2 | 4;
    if (type_mask & SYSTEM_BARS) != 0 {
        call.write_field(&args[0], &window_insets_system_field(), args[2].clone());
    }
    Ok(Some(DexExecutionResult::Value(args[0].clone())))
}

// cite: frameworks-base WindowInsets.java#setVisible
fn builder_set_visible(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let (DexValue::Int(type_mask), DexValue::Int(visible)) = (&args[1], &args[2]) else {
        return Ok(None);
    };
    let mut hidden = match call.read_field(&args[0], &window_insets_hidden_mask_field()) {
        Some(DexValue::Int(m)) => m,
        _ => 0,
    };
    if *visible == 0 {
        hidden |= *type_mask;
    } else {
        hidden &= !*type_mask;
    }
    call.write_field(
        &args[0],
        &window_insets_hidden_mask_field(),
        DexValue::Int(hidden),
    );
    Ok(Some(DexExecutionResult::Value(args[0].clone())))
}

fn type_mask(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let mask = match call.method().name.as_str() {
        "statusBars" => 1,
        "navigationBars" => 2,
        "captionBar" => 4,
        "ime" => 8,
        "systemGestures" => 16,
        "mandatorySystemGestures" => 32,
        "tappableElement" => 64,
        "displayCutout" => 128,
        "systemOverlays" => 512,
        "systemBars" => 1 | 2 | 4,
        "all" => -1,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(mask)))
}

fn callback_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &dispatch_mode_field())
        .map(|()| DexExecutionResult::Void))
}

fn callback_get_dispatch_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &dispatch_mode_field(), 0)
        .map(DexExecutionResult::Int))
}
