use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base AutofillManager.java#AutofillManager, AutofillCallback
// cite: frameworks-base AutofillValue.java#AutofillValue
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/autofill/AutofillManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AutofillManager.java#registerCallback, unregisterCallback
            MethodSpec {
                name: "registerCallback",
                proto: "(Landroid/view/autofill/AutofillManager$AutofillCallback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unregisterCallback",
                proto: "(Landroid/view/autofill/AutofillManager$AutofillCallback;)V",
                handler: noop_void,
            },
            // cite: frameworks-base AutofillManager.java#notifyViewVisibilityChanged
            MethodSpec {
                name: "notifyViewVisibilityChanged",
                proto: "(Landroid/view/View;IZ)V",
                handler: notify_view_visibility_changed,
            },
            // cite: frameworks-base AutofillManager.java#notifyValueChanged
            MethodSpec {
                name: "notifyValueChanged",
                proto: "(Landroid/view/View;ILandroid/view/autofill/AutofillValue;)V",
                handler: notify_value_changed,
            },
            // cite: frameworks-base AutofillManager.java#notifyViewEntered
            MethodSpec {
                name: "notifyViewEntered",
                proto: "(Landroid/view/View;ILandroid/graphics/Rect;)V",
                handler: notify_view_entered,
            },
            // cite: frameworks-base AutofillManager.java#notifyViewExited, cancel
            MethodSpec {
                name: "notifyViewExited",
                proto: "(Landroid/view/View;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "notifyViewExited",
                proto: "(Landroid/view/View;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancel",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/autofill/AutofillManager$AutofillCallback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AutofillManager.java#AutofillCallback
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/autofill/AutofillValue;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AutofillValue.java#forText
            MethodSpec {
                name: "forText",
                proto: "(Ljava/lang/CharSequence;)Landroid/view/autofill/AutofillValue;",
                handler: for_text,
            },
            // cite: frameworks-base AutofillValue.java#forToggle
            MethodSpec {
                name: "forToggle",
                proto: "(Z)Landroid/view/autofill/AutofillValue;",
                handler: for_toggle,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn is_nullable_object_like(call: &FrameworkCall<'_>, value: &DexValue) -> bool {
    matches!(value, DexValue::Null | DexValue::Int(0)) || call.value_is_object_like(value)
}

fn notify_view_visibility_changed(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !matches!(args[3], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn notify_value_changed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !is_nullable_object_like(call, &args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn notify_view_entered(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !is_nullable_object_like(call, &args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn for_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .autofill_value_for_text(invocation)
        .map(DexExecutionResult::Value))
}

fn for_toggle(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .autofill_value_for_toggle(invocation)
        .map(DexExecutionResult::Value))
}
