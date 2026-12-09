use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_PUBLIC,
};

// cite: frameworks-base Typeface.java#Typeface, DEFAULT, DEFAULT_BOLD, SANS_SERIF, SERIF, MONOSPACE, defaultFromStyle, create, createFromAsset
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/Typeface;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[
        StaticFieldSpec {
            name: "DEFAULT",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(default_ref),
        },
        StaticFieldSpec {
            name: "DEFAULT_BOLD",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(default_bold_ref),
        },
        StaticFieldSpec {
            name: "SANS_SERIF",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(default_ref),
        },
        StaticFieldSpec {
            name: "SERIF",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(serif_ref),
        },
        StaticFieldSpec {
            name: "MONOSPACE",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(monospace_ref),
        },
    ],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "defaultFromStyle",
            proto: "(I)Landroid/graphics/Typeface;",
            handler: default_from_style,
        },
        MethodSpec {
            name: "create",
            proto: "(Ljava/lang/String;I)Landroid/graphics/Typeface;",
            handler: create_from_family,
        },
        MethodSpec {
            name: "create",
            proto: "(Landroid/graphics/Typeface;IZ)Landroid/graphics/Typeface;",
            handler: create_from_typeface,
        },
        MethodSpec {
            name: "createFromAsset",
            proto:
                "(Landroid/content/res/AssetManager;Ljava/lang/String;)Landroid/graphics/Typeface;",
            handler: create_from_asset,
        },
    ],
}];

fn default_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/sans-serif:style/0",
    )))
}

fn default_bold_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/sans-serif:style/1",
    )))
}

fn serif_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/serif:style/0",
    )))
}

fn monospace_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/monospace:style/0",
    )))
}

// cite: frameworks-base Typeface.java#defaultFromStyle
fn default_from_style(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Int(style)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/graphics/Typeface;:family/sans-serif:style/{style}"
        )),
    ))))
}

// cite: frameworks-base Typeface.java#create
fn create_from_family(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::String(family), DexValue::Int(style)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/graphics/Typeface;:family/{family}:style/{style}"
        )),
    ))))
}

// cite: frameworks-base Typeface.java#createFromAsset
fn create_from_asset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([mgr, path_arg]) = call.args() else {
        return Ok(None);
    };
    if matches!(mgr, DexValue::Null) || matches!(path_arg, DexValue::Null) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let Some(path) = call.vm().string_text(path_arg) else {
        return Ok(None);
    };
    let normalized = format!("assets/{}", path.trim_start_matches('/'));
    if let Some(apk) = call.vm().cached_apk() {
        if apk.read_optional_file(&normalized)?.is_none() {
            let ex = call.alloc_object("Ljava/lang/RuntimeException;");
            let detail_field = crate::dex::DexFieldId {
                class_descriptor: "Ljava/lang/Throwable;".to_owned(),
                name: "detailMessage".to_owned(),
                type_descriptor: "Ljava/lang/String;".to_owned(),
            };
            call.vm().write_stored_instance_field(
                &ex,
                &detail_field,
                DexValue::String(Rc::from(format!("Font asset not found {path}"))),
            );
            return Ok(Some(DexExecutionResult::Throw(ex)));
        }
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/graphics/Typeface;:asset/{path}:style/0")),
    ))))
}

// cite: frameworks-base Typeface.java#create
fn create_from_typeface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([base, DexValue::Int(weight), DexValue::Int(italic)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(base) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/graphics/Typeface;:base/{}:weight/{weight}:italic/{}",
            call.value_identity_key(base),
            i32::from(*italic != 0)
        )),
    ))))
}
