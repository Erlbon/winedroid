use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base Context.java#TELEPHONY_SERVICE
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/telephony/TelephonyManager;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "getNetworkCountryIso",
            proto: "()Ljava/lang/String;",
            handler: empty_string,
        },
        MethodSpec {
            name: "getSimCountryIso",
            proto: "()Ljava/lang/String;",
            handler: empty_string,
        },
        MethodSpec {
            name: "getNetworkOperatorName",
            proto: "()Ljava/lang/String;",
            handler: empty_string,
        },
        MethodSpec {
            name: "getSimOperatorName",
            proto: "()Ljava/lang/String;",
            handler: empty_string,
        },
        MethodSpec {
            name: "getPhoneType",
            proto: "()I",
            handler: return_zero,
        },
        MethodSpec {
            name: "getSimState",
            proto: "()I",
            handler: return_one,
        },
    ],
}];

fn empty_string(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        "",
    )))))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}
