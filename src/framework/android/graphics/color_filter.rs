use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ENUM, ACC_FINAL,
    ACC_PUBLIC,
};

const PORTER_DUFF_MODES: &[&str] = &[
    "CLEAR", "SRC", "DST", "SRC_OVER", "DST_OVER", "SRC_IN", "DST_IN", "SRC_OUT", "DST_OUT",
    "SRC_ATOP", "DST_ATOP", "XOR", "DARKEN", "LIGHTEN", "MULTIPLY", "SCREEN", "ADD", "OVERLAY",
];

// cite: frameworks-base ColorFilter.java#ColorFilter
// cite: frameworks-base BlendModeColorFilter.java#BlendModeColorFilter
// cite: frameworks-base Xfermode.java#Xfermode
// cite: frameworks-base PorterDuff.java#Mode
// cite: frameworks-base PorterDuffXfermode.java#PorterDuffXfermode
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/BlendModeColorFilter;",
        superclass: Some("Landroid/graphics/ColorFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BlendModeColorFilter.java#BlendModeColorFilter
            MethodSpec {
                name: "<init>",
                proto: "(ILandroid/graphics/BlendMode;)V",
                handler: blend_mode_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Xfermode;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Xfermode.java#Xfermode
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: xfermode_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/PorterDuff$Mode;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: PORTER_DUFF_MODES,
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PorterDuff.java#Mode
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/PorterDuff$Mode;",
                handler: porter_duff_mode_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/PorterDuffXfermode;",
        superclass: Some("Landroid/graphics/Xfermode;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PorterDuffXfermode.java#PorterDuffXfermode
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/graphics/PorterDuff$Mode;)V",
                handler: porter_duff_xfermode_init,
            },
        ],
    },
];

fn blend_mode_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .blend_mode_color_filter_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Xfermode.java#Xfermode
fn xfermode_init(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base PorterDuff.java#Mode
fn porter_duff_mode_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let elements = PORTER_DUFF_MODES
        .iter()
        .map(|name| {
            DexValue::Reference(std::rc::Rc::from(format!(
                "Landroid/graphics/PorterDuff$Mode;.{name}"
            )))
        })
        .collect();
    Ok(Some(DexExecutionResult::Value(
        call.vm()
            .allocate_filled_array("[Landroid/graphics/PorterDuff$Mode;".to_owned(), elements),
    )))
}

// cite: frameworks-base PorterDuffXfermode.java#PorterDuffXfermode
fn porter_duff_xfermode_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, mode]) = call.args() else {
        return Ok(None);
    };
    if matches!(mode, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let receiver = receiver.clone();
    let mode = mode.clone();
    call.write_field(
        &receiver,
        &DexFieldId {
            class_descriptor: "Landroid/graphics/PorterDuffXfermode;".to_owned(),
            name: "mode".to_owned(),
            type_descriptor: "Landroid/graphics/PorterDuff$Mode;".to_owned(),
        },
        mode,
    );
    Ok(Some(DexExecutionResult::Void))
}
