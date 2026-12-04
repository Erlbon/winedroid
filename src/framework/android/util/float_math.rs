use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base FloatMath.java#FloatMath, floor, ceil, sin, cos, sqrt, exp, pow, hypot
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/util/FloatMath;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "floor",
            proto: "(F)F",
            handler: float_floor,
        },
        MethodSpec {
            name: "ceil",
            proto: "(F)F",
            handler: float_ceil,
        },
        MethodSpec {
            name: "sin",
            proto: "(F)F",
            handler: float_sin,
        },
        MethodSpec {
            name: "cos",
            proto: "(F)F",
            handler: float_cos,
        },
        MethodSpec {
            name: "sqrt",
            proto: "(F)F",
            handler: float_sqrt,
        },
        MethodSpec {
            name: "exp",
            proto: "(F)F",
            handler: float_exp,
        },
        MethodSpec {
            name: "pow",
            proto: "(FF)F",
            handler: float_pow,
        },
        MethodSpec {
            name: "hypot",
            proto: "(FF)F",
            handler: float_hypot,
        },
    ],
}];

fn arg_f32(value: &DexValue) -> Option<f32> {
    match value {
        DexValue::Float(v) => Some(*v),
        DexValue::Int(bits) => Some(f32::from_bits(*bits as u32)),
        _ => None,
    }
}

fn unary_f32(call: &FrameworkCall<'_>, op: fn(f32) -> f32) -> Result<Option<DexExecutionResult>> {
    let Some([raw]) = call.args() else {
        return Ok(None);
    };
    let Some(v) = arg_f32(raw) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(op(v)))))
}

fn binary_f32(
    call: &FrameworkCall<'_>,
    op: fn(f32, f32) -> f32,
) -> Result<Option<DexExecutionResult>> {
    let Some([raw_a, raw_b]) = call.args() else {
        return Ok(None);
    };
    let (Some(a), Some(b)) = (arg_f32(raw_a), arg_f32(raw_b)) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(op(a, b)))))
}

fn float_floor(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    unary_f32(call, f32::floor)
}

fn float_ceil(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    unary_f32(call, f32::ceil)
}

fn float_sin(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    unary_f32(call, f32::sin)
}

fn float_cos(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    unary_f32(call, f32::cos)
}

fn float_sqrt(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    unary_f32(call, f32::sqrt)
}

fn float_exp(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    unary_f32(call, f32::exp)
}

fn float_pow(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    binary_f32(call, f32::powf)
}

fn float_hypot(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    binary_f32(call, f32::hypot)
}
