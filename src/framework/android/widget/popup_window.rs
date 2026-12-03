use crate::dex::{DexFieldId, DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base PopupWindow.java#PopupWindow, OnDismissListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/PopupWindow;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PopupWindow.java#PopupWindow
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init_popup_window,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: init_popup_window,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: init_popup_window,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: init_popup_window,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: init_popup_window,
            },
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: init_popup_window_size,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/View;)V",
                handler: init_popup_window_view,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/View;II)V",
                handler: init_popup_window_view,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/View;IIZ)V",
                handler: init_popup_window_view,
            },
            // cite: frameworks-base PopupWindow.java#setBackgroundDrawable
            MethodSpec {
                name: "setBackgroundDrawable",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: set_background_drawable,
            },
            // cite: frameworks-base PopupWindow.java#getBackground
            MethodSpec {
                name: "getBackground",
                proto: "()Landroid/graphics/drawable/Drawable;",
                handler: get_background,
            },
            // cite: frameworks-base PopupWindow.java#setInputMethodMode
            MethodSpec {
                name: "setInputMethodMode",
                proto: "(I)V",
                handler: set_input_method_mode,
            },
            // cite: frameworks-base PopupWindow.java#getInputMethodMode
            MethodSpec {
                name: "getInputMethodMode",
                proto: "()I",
                handler: get_input_method_mode,
            },
            // cite: frameworks-base PopupWindow.java#setWindowLayoutType
            MethodSpec {
                name: "setWindowLayoutType",
                proto: "(I)V",
                handler: set_window_layout_type,
            },
            // cite: frameworks-base PopupWindow.java#getWindowLayoutType
            MethodSpec {
                name: "getWindowLayoutType",
                proto: "()I",
                handler: get_window_layout_type,
            },
            // cite: frameworks-base PopupWindow.java#setIsClippedToScreen, isClippedToScreen
            MethodSpec {
                name: "setIsClippedToScreen",
                proto: "(Z)V",
                handler: set_is_clipped_to_screen,
            },
            MethodSpec {
                name: "isClippedToScreen",
                proto: "()Z",
                handler: read_bool_field_default_false,
            },
            // cite: frameworks-base PopupWindow.java#setEpicenterBounds
            MethodSpec {
                name: "setEpicenterBounds",
                proto: "(Landroid/graphics/Rect;)V",
                handler: set_epicenter_bounds,
            },
            // cite: frameworks-base PopupWindow.java#getEpicenterBounds
            MethodSpec {
                name: "getEpicenterBounds",
                proto: "()Landroid/graphics/Rect;",
                handler: get_epicenter_bounds,
            },
            // cite: frameworks-base PopupWindow.java#setContentView
            MethodSpec {
                name: "setContentView",
                proto: "(Landroid/view/View;)V",
                handler: set_content_view,
            },
            // cite: frameworks-base PopupWindow.java#getContentView
            MethodSpec {
                name: "getContentView",
                proto: "()Landroid/view/View;",
                handler: get_content_view,
            },
            // cite: frameworks-base PopupWindow.java#getMaxAvailableHeight
            MethodSpec {
                name: "getMaxAvailableHeight",
                proto: "(Landroid/view/View;)I",
                handler: get_max_available_height,
            },
            MethodSpec {
                name: "getMaxAvailableHeight",
                proto: "(Landroid/view/View;I)I",
                handler: get_max_available_height,
            },
            MethodSpec {
                name: "getMaxAvailableHeight",
                proto: "(Landroid/view/View;IZ)I",
                handler: get_max_available_height,
            },
            // cite: frameworks-base PopupWindow.java#showAsDropDown, showAtLocation
            MethodSpec {
                name: "showAsDropDown",
                proto: "(Landroid/view/View;)V",
                handler: show,
            },
            MethodSpec {
                name: "showAsDropDown",
                proto: "(Landroid/view/View;II)V",
                handler: show,
            },
            MethodSpec {
                name: "showAsDropDown",
                proto: "(Landroid/view/View;III)V",
                handler: show,
            },
            MethodSpec {
                name: "showAtLocation",
                proto: "(Landroid/view/View;III)V",
                handler: show,
            },
            // cite: frameworks-base PopupWindow.java#dismiss
            MethodSpec {
                name: "dismiss",
                proto: "()V",
                handler: dismiss,
            },
            // cite: frameworks-base PopupWindow.java#setFocusable, isFocusable, setTouchable, isTouchable, setOutsideTouchable, isOutsideTouchable, setClippingEnabled, isClippingEnabled, setTouchModal, isTouchModal
            MethodSpec {
                name: "setFocusable",
                proto: "(Z)V",
                handler: write_bool_field,
            },
            MethodSpec {
                name: "isFocusable",
                proto: "()Z",
                handler: read_bool_field_default_false,
            },
            MethodSpec {
                name: "setTouchable",
                proto: "(Z)V",
                handler: write_bool_field,
            },
            MethodSpec {
                name: "isTouchable",
                proto: "()Z",
                handler: read_bool_field_default_true,
            },
            MethodSpec {
                name: "setOutsideTouchable",
                proto: "(Z)V",
                handler: write_bool_field,
            },
            MethodSpec {
                name: "isOutsideTouchable",
                proto: "()Z",
                handler: read_bool_field_default_false,
            },
            MethodSpec {
                name: "setClippingEnabled",
                proto: "(Z)V",
                handler: write_bool_field,
            },
            MethodSpec {
                name: "isClippingEnabled",
                proto: "()Z",
                handler: read_bool_field_default_true,
            },
            MethodSpec {
                name: "setTouchModal",
                proto: "(Z)V",
                handler: write_bool_field,
            },
            MethodSpec {
                name: "isTouchModal",
                proto: "()Z",
                handler: read_bool_field_default_true,
            },
            // cite: frameworks-base PopupWindow.java#setSoftInputMode, getSoftInputMode, setAnimationStyle, getAnimationStyle, setWidth, getWidth, setHeight, getHeight, setElevation, getElevation
            MethodSpec {
                name: "setSoftInputMode",
                proto: "(I)V",
                handler: write_int_field,
            },
            MethodSpec {
                name: "getSoftInputMode",
                proto: "()I",
                handler: read_int_field,
            },
            MethodSpec {
                name: "setAnimationStyle",
                proto: "(I)V",
                handler: write_int_field,
            },
            MethodSpec {
                name: "getAnimationStyle",
                proto: "()I",
                handler: read_int_field,
            },
            MethodSpec {
                name: "setWidth",
                proto: "(I)V",
                handler: write_int_field,
            },
            MethodSpec {
                name: "getWidth",
                proto: "()I",
                handler: read_int_field,
            },
            MethodSpec {
                name: "setHeight",
                proto: "(I)V",
                handler: write_int_field,
            },
            MethodSpec {
                name: "getHeight",
                proto: "()I",
                handler: read_int_field,
            },
            MethodSpec {
                name: "setElevation",
                proto: "(F)V",
                handler: write_float_field,
            },
            MethodSpec {
                name: "getElevation",
                proto: "()F",
                handler: read_float_field,
            },
            // cite: frameworks-base PopupWindow.java#setOnDismissListener, setTouchInterceptor
            MethodSpec {
                name: "setOnDismissListener",
                proto: "(Landroid/widget/PopupWindow$OnDismissListener;)V",
                handler: set_on_dismiss_listener,
            },
            MethodSpec {
                name: "setTouchInterceptor",
                proto: "(Landroid/view/View$OnTouchListener;)V",
                handler: set_touch_interceptor,
            },
            // cite: frameworks-base PopupWindow.java#update
            MethodSpec {
                name: "update",
                proto: "()V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(II)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(IIII)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(IIIIZ)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(Landroid/view/View;II)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(Landroid/view/View;IIII)V",
                handler: update,
            },
            // cite: frameworks-base PopupWindow.java#setOverlapAnchor, getOverlapAnchor
            MethodSpec {
                name: "setOverlapAnchor",
                proto: "(Z)V",
                handler: set_overlap_anchor,
            },
            MethodSpec {
                name: "getOverlapAnchor",
                proto: "()Z",
                handler: read_bool_field_default_false,
            },
            // cite: frameworks-base PopupWindow.java#isShowing
            MethodSpec {
                name: "isShowing",
                proto: "()Z",
                handler: is_showing,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/PopupWindow$OnDismissListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn popup_field(name: &str, type_descriptor: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/PopupWindow;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}

fn bool_field_name(method_name: &str) -> &'static str {
    match method_name {
        "setFocusable" | "isFocusable" => "mFocusable",
        "setTouchable" | "isTouchable" => "mTouchable",
        "setOutsideTouchable" | "isOutsideTouchable" => "mOutsideTouchable",
        "setClippingEnabled" | "isClippingEnabled" => "mClippingEnabled",
        "setTouchModal" | "isTouchModal" => "mTouchModal",
        "isClippedToScreen" => "mClipToScreen",
        "getOverlapAnchor" => "mOverlapAnchor",
        _ => "mUnknownBool",
    }
}

fn int_field_name_and_default(method_name: &str) -> (&'static str, i32) {
    match method_name {
        "setSoftInputMode" | "getSoftInputMode" => ("mSoftInputMode", 0),
        "setAnimationStyle" | "getAnimationStyle" => ("mAnimationStyle", -1),
        "setWidth" | "getWidth" => ("mWidth", -2),
        "setHeight" | "getHeight" => ("mHeight", -2),
        _ => ("mUnknownInt", 0),
    }
}

fn init_defaults(call: &mut FrameworkCall<'_>, receiver: &DexValue) {
    call.write_field(receiver, &popup_field("mTouchable", "Z"), DexValue::Int(1));
    call.write_field(
        receiver,
        &popup_field("mClippingEnabled", "Z"),
        DexValue::Int(1),
    );
    call.write_field(receiver, &popup_field("mTouchModal", "Z"), DexValue::Int(1));
    call.write_field(receiver, &popup_field("mWidth", "I"), DexValue::Int(-2));
    call.write_field(receiver, &popup_field("mHeight", "I"), DexValue::Int(-2));
}

fn init_popup_window(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let Some(receiver) = args.first().cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if !call.value_is_object_like(&receiver) {
        return Ok(None);
    }
    init_defaults(call, &receiver);
    Ok(Some(DexExecutionResult::Void))
}

fn init_popup_window_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let (DexValue::Int(width), DexValue::Int(height)) = (&args[1], &args[2]) else {
        return Ok(None);
    };
    let receiver = args[0].clone();
    init_defaults(call, &receiver);
    call.write_field(
        &receiver,
        &popup_field("mWidth", "I"),
        DexValue::Int(*width),
    );
    call.write_field(
        &receiver,
        &popup_field("mHeight", "I"),
        DexValue::Int(*height),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn init_popup_window_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() < 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let receiver = args[0].clone();
    let content_view = args[1].clone();
    init_defaults(call, &receiver);
    call.write_field(
        &receiver,
        &popup_field("contentView", "Landroid/view/View;"),
        content_view,
    );
    if let (Some(DexValue::Int(width)), Some(DexValue::Int(height))) = (args.get(2), args.get(3)) {
        call.write_field(
            &receiver,
            &popup_field("mWidth", "I"),
            DexValue::Int(*width),
        );
        call.write_field(
            &receiver,
            &popup_field("mHeight", "I"),
            DexValue::Int(*height),
        );
    }
    if let Some(DexValue::Int(focusable)) = args.get(4) {
        call.write_field(
            &receiver,
            &popup_field("mFocusable", "Z"),
            DexValue::Int(i32::from(*focusable != 0)),
        );
    }
    Ok(Some(DexExecutionResult::Void))
}

fn write_bool_field(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(val) = args[1] else {
        return Ok(None);
    };
    let field = popup_field(bool_field_name(call.method().name.as_str()), "Z");
    call.write_field(&args[0], &field, DexValue::Int(i32::from(val != 0)));
    Ok(Some(DexExecutionResult::Void))
}

fn read_bool_field_default_false(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    read_bool_field_with_default(call, 0)
}

fn read_bool_field_default_true(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    read_bool_field_with_default(call, 1)
}

fn read_bool_field_with_default(
    call: &mut FrameworkCall<'_>,
    default: i32,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let field = popup_field(bool_field_name(call.method().name.as_str()), "Z");
    let value = match call.read_field(&args[0], &field) {
        Some(DexValue::Int(v)) => i32::from(v != 0),
        _ => default,
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn write_int_field(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(val) = args[1] else {
        return Ok(None);
    };
    let (name, _) = int_field_name_and_default(call.method().name.as_str());
    call.write_field(&args[0], &popup_field(name, "I"), DexValue::Int(val));
    Ok(Some(DexExecutionResult::Void))
}

fn read_int_field(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let (name, default) = int_field_name_and_default(call.method().name.as_str());
    let value = match call.read_field(&args[0], &popup_field(name, "I")) {
        Some(DexValue::Int(v)) => v,
        _ => default,
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn write_float_field(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let elevation = match args[1] {
        DexValue::Float(v) => v,
        DexValue::Int(bits) => f32::from_bits(bits as u32),
        _ => return Ok(None),
    };
    call.write_field(
        &args[0],
        &popup_field("mElevation", "F"),
        DexValue::Float(elevation),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn read_float_field(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let value = match call.read_field(&args[0], &popup_field("mElevation", "F")) {
        Some(DexValue::Float(v)) => v,
        Some(DexValue::Int(bits)) => f32::from_bits(bits as u32),
        _ => 0.0,
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(value))))
}

fn set_on_dismiss_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let listener = if matches!(args[1], DexValue::Null | DexValue::Int(0)) {
        DexValue::Null
    } else if call.value_is_object_like(&args[1]) {
        args[1].clone()
    } else {
        return Ok(None);
    };
    call.write_field(
        &args[0],
        &popup_field(
            "mOnDismissListener",
            "Landroid/widget/PopupWindow$OnDismissListener;",
        ),
        listener,
    );
    Ok(Some(DexExecutionResult::Void))
}

fn set_touch_interceptor(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let listener = if matches!(args[1], DexValue::Null | DexValue::Int(0)) {
        DexValue::Null
    } else if call.value_is_object_like(&args[1]) {
        args[1].clone()
    } else {
        return Ok(None);
    };
    call.write_field(
        &args[0],
        &popup_field("mTouchInterceptor", "Landroid/view/View$OnTouchListener;"),
        listener,
    );
    Ok(Some(DexExecutionResult::Void))
}

fn set_background_drawable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_background(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_background(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_background(invocation)
        .map(DexExecutionResult::Value))
}

fn set_input_method_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_input_method_mode(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_input_method_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_input_method_mode(invocation)
        .map(DexExecutionResult::Int))
}

fn set_window_layout_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_window_layout_type(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_window_layout_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_window_layout_type(invocation)
        .map(DexExecutionResult::Int))
}

fn set_is_clipped_to_screen(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_is_clipped_to_screen(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_epicenter_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_epicenter_bounds(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_epicenter_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_epicenter_bounds(invocation)
        .map(DexExecutionResult::Value))
}

fn set_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_content_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_content_view(invocation)
        .map(DexExecutionResult::Value))
}

fn get_max_available_height(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .popup_window_max_available_height(invocation)
        .map(DexExecutionResult::Int))
}

fn show(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let is_dropdown = call.method().name == "showAsDropDown";
    Ok(call
        .vm()
        .show_popup_window_with_mode(invocation, is_dropdown)
        .map(|()| DexExecutionResult::Void))
}

fn update(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .update_popup_window(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn dismiss(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let was_showing = call.vm().popup_window_is_showing(invocation) == Some(1);
    let receiver = invocation.arguments.first().cloned();
    if call.vm().dismiss_popup_window(invocation).is_none() {
        return Ok(None);
    }
    if was_showing {
        if let Some(receiver) = receiver {
            let listener = call.read_field(
                &receiver,
                &popup_field(
                    "mOnDismissListener",
                    "Landroid/widget/PopupWindow$OnDismissListener;",
                ),
            );
            if let Some(listener) = listener {
                if let Some(class_descriptor) = call.value_class_descriptor(&listener) {
                    let method = DexMethodId {
                        class_descriptor: class_descriptor.to_owned(),
                        name: "onDismiss".to_owned(),
                        proto: DexProto {
                            shorty: "V".to_owned(),
                            return_type: "V".to_owned(),
                            parameters: Vec::new(),
                        },
                    };
                    if let Some(resolved) = call
                        .vm()
                        .resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
                    {
                        let depth = call.depth();
                        let _ = call.vm().execute_method(
                            None,
                            &resolved,
                            Some(&[listener]),
                            depth + 1,
                        )?;
                    }
                }
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_overlap_anchor(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_overlap_anchor(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn is_showing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .popup_window_is_showing(invocation)
        .map(DexExecutionResult::Int))
}
