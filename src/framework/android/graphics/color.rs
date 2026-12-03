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
        // cite: frameworks-base Color.java#rgb
        MethodSpec {
            name: "rgb",
            proto: "(III)I",
            handler: rgb,
        },
        // cite: frameworks-base Color.java#alpha
        MethodSpec {
            name: "alpha",
            proto: "(I)I",
            handler: alpha,
        },
        // cite: frameworks-base Color.java#red
        MethodSpec {
            name: "red",
            proto: "(I)I",
            handler: red,
        },
        // cite: frameworks-base Color.java#green
        MethodSpec {
            name: "green",
            proto: "(I)I",
            handler: green,
        },
        // cite: frameworks-base Color.java#blue
        MethodSpec {
            name: "blue",
            proto: "(I)I",
            handler: blue,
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

fn rgb(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 {
        return Ok(None);
    }
    let (DexValue::Int(red), DexValue::Int(green), DexValue::Int(blue)) =
        (&args[0], &args[1], &args[2])
    else {
        return Ok(None);
    };
    let color = (0xff_i32 << 24) | ((red & 0xff) << 16) | ((green & 0xff) << 8) | (blue & 0xff);
    Ok(Some(DexExecutionResult::Int(color)))
}

fn alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(color)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int((*color as u32 >> 24) as i32)))
}

fn red(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(color)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int((*color >> 16) & 0xff)))
}

fn green(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(color)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int((*color >> 8) & 0xff)))
}

fn blue(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(color)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(*color & 0xff)))
}
