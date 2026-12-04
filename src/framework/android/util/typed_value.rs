use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_PUBLIC,
};

// cite: frameworks-base TypedValue.java#TypedValue, COMPLEX_UNIT_PX, COMPLEX_UNIT_DIP, COMPLEX_UNIT_SP, COMPLEX_UNIT_PT, COMPLEX_UNIT_IN, COMPLEX_UNIT_MM, applyDimension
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
fn apply_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(unit), raw_value, metrics]) = call.args() else {
        return Ok(None);
    };
    let value = match raw_value {
        DexValue::Float(v) => *v,
        DexValue::Int(bits) => f32::from_bits(*bits as u32),
        _ => return Ok(None),
    };
    let result = match *unit {
        0 => value,
        1 => value * read_metric_float(call, metrics, "density", 1.0),
        2 => value * read_metric_float(call, metrics, "scaledDensity", 1.0),
        3 => value * read_metric_float(call, metrics, "xdpi", 160.0) * (1.0 / 72.0),
        4 => value * read_metric_float(call, metrics, "xdpi", 160.0),
        5 => value * read_metric_float(call, metrics, "xdpi", 160.0) * (1.0 / 25.4),
        _ => 0.0,
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(result))))
}
