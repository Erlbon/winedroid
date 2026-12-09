use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_PUBLIC,
};

// cite: frameworks-base Context.java#TELEPHONY_SERVICE
// cite: frameworks-base PhoneStateListener.java#PhoneStateListener, LISTEN_NONE, LISTEN_CALL_STATE, onCallStateChanged
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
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
            MethodSpec {
                name: "getCallState",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "listen",
                proto: "(Landroid/telephony/PhoneStateListener;I)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/telephony/PhoneStateListener;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "LISTEN_NONE",
                type_descriptor: "I",
                value: StaticFieldValue::Int(0),
            },
            StaticFieldSpec {
                name: "LISTEN_CALL_STATE",
                type_descriptor: "I",
                value: StaticFieldValue::Int(0x0000_0020),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onCallStateChanged",
                proto: "(ILjava/lang/String;)V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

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
