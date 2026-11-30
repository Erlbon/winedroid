use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base LocaleList.java#LocaleList
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/os/LocaleList;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/os/Parcelable;"],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base LocaleList.java#LocaleList
        MethodSpec {
            name: "<init>",
            proto: "([Ljava/util/Locale;)V",
            handler: noop_void,
        },
        // cite: frameworks-base LocaleList.java#getDefault
        MethodSpec {
            name: "getDefault",
            proto: "()Landroid/os/LocaleList;",
            handler: get_default,
        },
        // cite: frameworks-base LocaleList.java#toLanguageTags
        MethodSpec {
            name: "toLanguageTags",
            proto: "()Ljava/lang/String;",
            handler: to_language_tags,
        },
        // cite: frameworks-base LocaleList.java#isEmpty
        MethodSpec {
            name: "isEmpty",
            proto: "()Z",
            handler: return_zero,
        },
        // cite: frameworks-base LocaleList.java#size
        MethodSpec {
            name: "size",
            proto: "()I",
            handler: return_one,
        },
        // cite: frameworks-base LocaleList.java#get
        MethodSpec {
            name: "get",
            proto: "(I)Ljava/util/Locale;",
            handler: get_locale,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn get_default(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/LocaleList;.bootstrap"),
    ))))
}

fn to_language_tags(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        "en-US",
    )))))
}

fn get_locale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let [_, DexValue::Int(index)] = args else {
        return Ok(None);
    };
    if *index != 0 {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/Locale;:default"),
    ))))
}
