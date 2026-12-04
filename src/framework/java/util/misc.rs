use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::primitives_impl as java_primitives;
use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_FINAL, ACC_PUBLIC,
};

// cite: libcore Objects.java#Objects
// cite: libcore Locale.java#Locale, ROOT, US, UK, ENGLISH, CANADA, CANADA_FRENCH, FRANCE, GERMAN
// cite: libcore BitSet.java#BitSet
// cite: libcore Currency.java#Currency
// cite: libcore NoSuchElementException.java#NoSuchElementException
// cite: libcore ConcurrentModificationException.java#ConcurrentModificationException
// cite: libcore Level.java#Level, OFF, SEVERE, WARNING, INFO, CONFIG, FINE, FINER, FINEST, ALL
// cite: libcore Logger.java#Logger, getLogger, isLoggable, log, info, warning, severe, fine, finer, finest
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Objects;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "toString",
                proto: "(Ljava/lang/Object;)Ljava/lang/String;",
                handler: objects_to_string,
            },
            MethodSpec {
                name: "requireNonNull",
                proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
                handler: objects_require_non_null,
            },
            MethodSpec {
                name: "requireNonNull",
                proto: "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;",
                handler: objects_require_non_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Locale;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "ROOT",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_root),
            },
            StaticFieldSpec {
                name: "US",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_us),
            },
            StaticFieldSpec {
                name: "UK",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_uk),
            },
            StaticFieldSpec {
                name: "ENGLISH",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_english),
            },
            StaticFieldSpec {
                name: "CANADA",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_canada),
            },
            StaticFieldSpec {
                name: "CANADA_FRENCH",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_canada_french),
            },
            StaticFieldSpec {
                name: "FRANCE",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_france),
            },
            StaticFieldSpec {
                name: "GERMAN",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_german),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getDefault",
                proto: "()Ljava/util/Locale;",
                handler: locale_get_default,
            },
            MethodSpec {
                name: "forLanguageTag",
                proto: "(Ljava/lang/String;)Ljava/util/Locale;",
                handler: locale_for_language_tag,
            },
            MethodSpec {
                name: "getCountry",
                proto: "()Ljava/lang/String;",
                handler: locale_get_country,
            },
            // cite: libcore Locale.java#getLanguage
            MethodSpec {
                name: "getLanguage",
                proto: "()Ljava/lang/String;",
                handler: locale_get_language,
            },
            MethodSpec {
                name: "getDisplayLanguage",
                proto: "()Ljava/lang/String;",
                handler: locale_get_display_language,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/BitSet;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Currency;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/NoSuchElementException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/ConcurrentModificationException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/logging/Level;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "OFF",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_off),
            },
            StaticFieldSpec {
                name: "SEVERE",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_severe),
            },
            StaticFieldSpec {
                name: "WARNING",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_warning),
            },
            StaticFieldSpec {
                name: "INFO",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_info),
            },
            StaticFieldSpec {
                name: "CONFIG",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_config),
            },
            StaticFieldSpec {
                name: "FINE",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_fine),
            },
            StaticFieldSpec {
                name: "FINER",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_finer),
            },
            StaticFieldSpec {
                name: "FINEST",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_finest),
            },
            StaticFieldSpec {
                name: "ALL",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_all),
            },
        ],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/logging/Logger;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getLogger",
                proto: "(Ljava/lang/String;)Ljava/util/logging/Logger;",
                handler: logger_get_logger,
            },
            MethodSpec {
                name: "getLogger",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Ljava/util/logging/Logger;",
                handler: logger_get_logger,
            },
            MethodSpec {
                name: "isLoggable",
                proto: "(Ljava/util/logging/Level;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Object;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;[Ljava/lang/Object;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "info",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "warning",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "severe",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "fine",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "finer",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "finest",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
        ],
    },
];

fn locale_root(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:ROOT",
    )))
}
fn locale_us(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:US",
    )))
}
fn locale_uk(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:UK",
    )))
}
fn locale_english(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:ENGLISH",
    )))
}
fn locale_canada(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:CANADA",
    )))
}
fn locale_canada_french(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:CANADA_FRENCH",
    )))
}
fn locale_france(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:FRANCE",
    )))
}
fn locale_german(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:GERMAN",
    )))
}

fn objects_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .objects_to_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn objects_require_non_null(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::objects_require_non_null(invocation).map(DexExecutionResult::Value))
}

fn locale_get_default(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Ljava/util/Locale;:default"),
    ))))
}

fn locale_for_language_tag(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::locale_for_language_tag(invocation).map(DexExecutionResult::Value))
}

fn locale_get_country(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from("US"),
    ))))
}

// cite: libcore Locale.java#getLanguage
fn locale_get_language(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let lang = match call.arg(0) {
        Some(DexValue::Reference(reference)) => {
            match reference.strip_prefix("Ljava/util/Locale;:") {
                Some("ROOT") => "",
                Some("FRANCE" | "CANADA_FRENCH") => "fr",
                Some("GERMAN") => "de",
                Some(tag) if tag.contains('-') => tag.split('-').next().unwrap_or("en"),
                Some(tag) if tag.contains('_') => tag.split('_').next().unwrap_or("en"),
                Some("default" | "US" | "UK" | "ENGLISH" | "CANADA") | None => "en",
                Some(tag) => tag,
            }
        }
        _ => "en",
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(lang.to_ascii_lowercase()),
    ))))
}

fn locale_get_display_language(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from("English"),
    ))))
}

fn level_off(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:OFF",
    )))
}
fn level_severe(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:SEVERE",
    )))
}
fn level_warning(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:WARNING",
    )))
}
fn level_info(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:INFO",
    )))
}
fn level_config(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:CONFIG",
    )))
}
fn level_fine(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:FINE",
    )))
}
fn level_finer(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:FINER",
    )))
}
fn level_finest(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:FINEST",
    )))
}
fn level_all(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/logging/Level;:ALL",
    )))
}

fn logger_get_logger(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let logger = call.alloc_object("Ljava/util/logging/Logger;");
    Ok(Some(DexExecutionResult::Value(logger)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}
