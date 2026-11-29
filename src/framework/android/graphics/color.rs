use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: frameworks-base Color.java#Color
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/Color;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Color.java#argb
        MethodSpec {
            name: "argb",
            proto: "(IIII)I",
            handler: argb,
        },
    ],
}];

fn argb(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    let (DexValue::Int(alpha), DexValue::Int(red), DexValue::Int(green), DexValue::Int(blue)) =
        (&args[0], &args[1], &args[2], &args[3])
    else {
        return Ok(None);
    };
    let color =
        ((alpha & 0xff) << 24) | ((red & 0xff) << 16) | ((green & 0xff) << 8) | (blue & 0xff);
    Ok(Some(DexExecutionResult::Int(color)))
}
