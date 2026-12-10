use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_PUBLIC,
};

// cite: frameworks-base TypedValue.java#TypedValue, COMPLEX_UNIT_PX, COMPLEX_UNIT_DIP, COMPLEX_UNIT_SP, COMPLEX_UNIT_PT, COMPLEX_UNIT_IN, COMPLEX_UNIT_MM, applyDimension, complexToFloat, complexToDimension, complexToDimensionPixelSize, complexToDimensionPixelOffset, getDimension
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/util/TypedValue;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[
        StaticFieldSpec {
            name: "COMPLEX_UNIT_PX",
            type_descriptor: "I",
            value: StaticFieldValue::Int(0),
        },
        StaticFieldSpec {
            name: "COMPLEX_UNIT_DIP",
            type_descriptor: "I",
            value: StaticFieldValue::Int(1),
        },
        StaticFieldSpec {
            name: "COMPLEX_UNIT_SP",
            type_descriptor: "I",
            value: StaticFieldValue::Int(2),
        },
        StaticFieldSpec {
            name: "COMPLEX_UNIT_PT",
            type_descriptor: "I",
            value: StaticFieldValue::Int(3),
        },
        StaticFieldSpec {
            name: "COMPLEX_UNIT_IN",
            type_descriptor: "I",
            value: StaticFieldValue::Int(4),
        },
        StaticFieldSpec {
            name: "COMPLEX_UNIT_MM",
            type_descriptor: "I",
            value: StaticFieldValue::Int(5),
        },
    ],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base TypedValue.java#TypedValue
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base TypedValue.java#applyDimension
        MethodSpec {
            name: "applyDimension",
            proto: "(IFLandroid/util/DisplayMetrics;)F",
            handler: apply_dimension,
        },
        // cite: frameworks-base TypedValue.java#complexToFloat
        MethodSpec {
            name: "complexToFloat",
            proto: "(I)F",
            handler: complex_to_float_method,
        },
        // cite: frameworks-base TypedValue.java#complexToDimension
        MethodSpec {
            name: "complexToDimension",
            proto: "(ILandroid/util/DisplayMetrics;)F",
            handler: complex_to_dimension_method,
        },
        // cite: frameworks-base TypedValue.java#complexToDimensionPixelOffset
        MethodSpec {
            name: "complexToDimensionPixelOffset",
            proto: "(ILandroid/util/DisplayMetrics;)I",
            handler: complex_to_dimension_pixel_offset,
        },
        // cite: frameworks-base TypedValue.java#complexToDimensionPixelSize
        MethodSpec {
            name: "complexToDimensionPixelSize",
            proto: "(ILandroid/util/DisplayMetrics;)I",
            handler: complex_to_dimension_pixel_size,
        },
        // cite: frameworks-base TypedValue.java#getDimension, getFloat
        MethodSpec {
            name: "getDimension",
            proto: "(Landroid/util/DisplayMetrics;)F",
            handler: get_dimension,
        },
        MethodSpec {
            name: "getFloat",
            proto: "()F",
            handler: get_float,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn read_metric_float(
    call: &FrameworkCall<'_>,
    metrics: &DexValue,
    name: &str,
    default: f32,
) -> f32 {
    let field = DexFieldId {
        class_descriptor: "Landroid/util/DisplayMetrics;".to_owned(),
        type_descriptor: "F".to_owned(),
        name: name.to_owned(),
    };
    match call.vm().read_stored_instance_field(metrics, &field) {
        Some(DexValue::Float(v)) => v,
        Some(DexValue::Int(bits)) => f32::from_bits(bits as u32),
        _ => default,
    }
}

// cite: frameworks-base TypedValue.java#applyDimension
fn apply_dimension_value(
    call: &FrameworkCall<'_>,
    unit: i32,
    value: f32,
    metrics: &DexValue,
) -> f32 {
    match unit {
        0 => value,
        1 => value * read_metric_float(call, metrics, "density", 1.0),
        2 => value * read_metric_float(call, metrics, "scaledDensity", 1.0),
        3 => value * read_metric_float(call, metrics, "xdpi", 160.0) * (1.0 / 72.0),
        4 => value * read_metric_float(call, metrics, "xdpi", 160.0),
        5 => value * read_metric_float(call, metrics, "xdpi", 160.0) * (1.0 / 25.4),
        _ => 0.0,
    }
}

// cite: frameworks-base TypedValue.java#complexToFloat, RADIX_MULTS
fn complex_to_float(complex: i32) -> f32 {
    const MANTISSA_MULT: f32 = 1.0 / ((1u32 << 8) as f32);
    const RADIX_MULTS: [f32; 4] = [
        1.0 * MANTISSA_MULT,
        (1.0 / ((1u32 << 7) as f32)) * MANTISSA_MULT,
        (1.0 / ((1u32 << 15) as f32)) * MANTISSA_MULT,
        (1.0 / ((1u32 << 23) as f32)) * MANTISSA_MULT,
    ];
    let mantissa = (complex & (0x00ff_ffff_u32 << 8) as i32) as f32;
    let radix = ((complex >> 4) & 0x3) as usize;
    mantissa * RADIX_MULTS[radix]
}

// cite: frameworks-base TypedValue.java#applyDimension
fn apply_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(unit), raw_value, metrics]) = call.args() else {
        return Ok(None);
    };
    let value = match raw_value {
        DexValue::Float(v) => *v,
        DexValue::Int(bits) => f32::from_bits(*bits as u32),
        _ => return Ok(None),
    };
    let result = apply_dimension_value(call, *unit, value, metrics);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(result))))
}

// cite: frameworks-base TypedValue.java#complexToFloat
fn complex_to_float_method(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(complex)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(
        complex_to_float(*complex),
    ))))
}

// cite: frameworks-base TypedValue.java#complexToDimension
fn complex_to_dimension_method(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(data), metrics]) = call.args() else {
        return Ok(None);
    };
    let unit = *data & 0xf;
    let result = apply_dimension_value(call, unit, complex_to_float(*data), metrics);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(result))))
}

// cite: frameworks-base TypedValue.java#complexToDimensionPixelOffset
fn complex_to_dimension_pixel_offset(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(data), metrics]) = call.args() else {
        return Ok(None);
    };
    let unit = *data & 0xf;
    let result = apply_dimension_value(call, unit, complex_to_float(*data), metrics) as i32;
    Ok(Some(DexExecutionResult::Int(result)))
}

// cite: frameworks-base TypedValue.java#complexToDimensionPixelSize
fn complex_to_dimension_pixel_size(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(data), metrics]) = call.args() else {
        return Ok(None);
    };
    let unit = *data & 0xf;
    let value = complex_to_float(*data);
    let f = apply_dimension_value(call, unit, value, metrics);
    let res = (if f >= 0.0 { f + 0.5 } else { f - 0.5 }) as i32;
    let px = if res != 0 {
        res
    } else if value == 0.0 {
        0
    } else if value > 0.0 {
        1
    } else {
        -1
    };
    Ok(Some(DexExecutionResult::Int(px)))
}

// cite: frameworks-base TypedValue.java#getDimension
fn get_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, metrics]) = call.args() else {
        return Ok(None);
    };
    let data_field = DexFieldId {
        class_descriptor: "Landroid/util/TypedValue;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "data".to_owned(),
    };
    let data = match call.read_field(receiver, &data_field) {
        Some(DexValue::Int(v)) => v,
        _ => 0,
    };
    let unit = data & 0xf;
    let result = apply_dimension_value(call, unit, complex_to_float(data), metrics);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(result))))
}

// cite: frameworks-base TypedValue.java#getFloat
fn get_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let data_field = DexFieldId {
        class_descriptor: "Landroid/util/TypedValue;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "data".to_owned(),
    };
    let data = match call.read_field(receiver, &data_field) {
        Some(DexValue::Int(v)) => v,
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(
        f32::from_bits(data as u32),
    ))))
}
