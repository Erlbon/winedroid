use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: libcore DecimalFormatSymbols.java#DecimalFormatSymbols, getInstance, getDecimalSeparator, getGroupingSeparator, getZeroDigit, getMinusSign
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/icu/text/DecimalFormatSymbols;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"],
    modifiers: ACC_PUBLIC,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/util/Locale;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "getInstance",
            proto: "()Landroid/icu/text/DecimalFormatSymbols;",
            handler: get_instance,
        },
        MethodSpec {
            name: "getInstance",
            proto: "(Ljava/util/Locale;)Landroid/icu/text/DecimalFormatSymbols;",
            handler: get_instance,
        },
        MethodSpec {
            name: "getDecimalSeparator",
            proto: "()C",
            handler: get_decimal_separator,
        },
        MethodSpec {
            name: "getGroupingSeparator",
            proto: "()C",
            handler: get_grouping_separator,
        },
        MethodSpec {
            name: "getZeroDigit",
            proto: "()C",
            handler: get_zero_digit,
        },
        MethodSpec {
            name: "getMinusSign",
            proto: "()C",
            handler: get_minus_sign,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn get_instance(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/icu/text/DecimalFormatSymbols;:default"),
    ))))
}

fn get_decimal_separator(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int('.' as i32)))
}

fn get_grouping_separator(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(',' as i32)))
}

fn get_zero_digit(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int('0' as i32)))
}

fn get_minus_sign(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int('-' as i32)))
}
