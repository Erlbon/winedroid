use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_ENUM, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base ColorSpace.java#ColorSpace, Named
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorSpace;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ColorSpace.java#get
            MethodSpec {
                name: "get",
                proto: "(Landroid/graphics/ColorSpace$Named;)Landroid/graphics/ColorSpace;",
                handler: get_named,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorSpace$Named;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "SRGB",
            "LINEAR_SRGB",
            "EXTENDED_SRGB",
            "LINEAR_EXTENDED_SRGB",
            "BT709",
            "BT2020",
            "DCI_P3",
            "DISPLAY_P3",
            "NTSC_1953",
            "SMPTE_C",
            "ADOBE_RGB",
            "PRO_PHOTO_RGB",
            "ACES",
            "ACESCG",
            "CIE_XYZ",
            "CIE_LAB",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn get_named(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    match &args[0] {
        DexValue::Reference(_) | DexValue::Object(_) => {
            let key = call.value_identity_key(&args[0]);
            Ok(Some(DexExecutionResult::Value(DexValue::Reference(
                Rc::from(format!("Landroid/graphics/ColorSpace;:{key}")),
            ))))
        }
        _ => Ok(None),
    }
}
