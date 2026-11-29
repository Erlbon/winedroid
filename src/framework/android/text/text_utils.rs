use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC,
};

// cite: frameworks-base TextUtils.java#TextUtils, TruncateAt, EllipsizeCallback, getLayoutDirectionFromLocale, isEmpty, equals
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/TextUtils;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getLayoutDirectionFromLocale",
                proto: "(Ljava/util/Locale;)I",
                handler: get_layout_direction_from_locale,
            },
            MethodSpec {
                name: "isEmpty",
                proto: "(Ljava/lang/CharSequence;)Z",
                handler: is_empty,
            },
            MethodSpec {
                name: "equals",
                proto: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z",
                handler: equals,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/TextUtils$TruncateAt;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &["START", "MIDDLE", "END", "MARQUEE", "END_SMALL"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/TextUtils$EllipsizeCallback;",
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

// cite: frameworks-base TextUtils.java#getLayoutDirectionFromLocale
fn get_layout_direction_from_locale(
    _: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

// cite: frameworks-base TextUtils.java#isEmpty
fn is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let result = match &args[0] {
        DexValue::Null | DexValue::Int(0) => Some(1),
        DexValue::String(value) => Some(i32::from(value.is_empty())),
        DexValue::Object(_) | DexValue::Reference(_) => Some(0),
        DexValue::Uninitialized | DexValue::Int(_) | DexValue::Long(_) | DexValue::Float(_) => None,
    };
    Ok(result.map(DexExecutionResult::Int))
}

fn is_android_null_value(value: &DexValue) -> bool {
    matches!(value, DexValue::Null | DexValue::Int(0))
}

// cite: frameworks-base TextUtils.java#equals
fn equals(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let left = &args[0];
    let right = &args[1];
    let left_null = is_android_null_value(left);
    let right_null = is_android_null_value(right);
    if left_null || right_null {
        return Ok(Some(DexExecutionResult::Int(i32::from(
            left_null && right_null,
        ))));
    }
    let equal = match (left, right) {
        (DexValue::String(left), DexValue::String(right)) => left == right,
        (DexValue::Object(_), DexValue::Object(_))
        | (DexValue::Object(_), DexValue::Reference(_))
        | (DexValue::Reference(_), DexValue::Object(_))
        | (DexValue::Reference(_), DexValue::Reference(_)) => left == right,
        _ => false,
    };
    Ok(Some(DexExecutionResult::Int(i32::from(equal))))
}
