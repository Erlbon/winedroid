use std::rc::Rc;

use crate::dex_interpreter::DexValue;
use crate::framework::{
    FrameworkClassSpec, FrameworkFieldContext, StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base TextDirectionHeuristic.java#TextDirectionHeuristic
// cite: frameworks-base TextDirectionHeuristics.java#TextDirectionHeuristics, LTR, RTL, FIRSTSTRONG_LTR, FIRSTSTRONG_RTL, ANYRTL_LTR, LOCALE
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/TextDirectionHeuristic;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/TextDirectionHeuristics;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "LTR",
                type_descriptor: "Landroid/text/TextDirectionHeuristic;",
                value: StaticFieldValue::Dynamic(ltr_ref),
            },
            StaticFieldSpec {
                name: "RTL",
                type_descriptor: "Landroid/text/TextDirectionHeuristic;",
                value: StaticFieldValue::Dynamic(rtl_ref),
            },
            StaticFieldSpec {
                name: "FIRSTSTRONG_LTR",
                type_descriptor: "Landroid/text/TextDirectionHeuristic;",
                value: StaticFieldValue::Dynamic(firststrong_ltr_ref),
            },
            StaticFieldSpec {
                name: "FIRSTSTRONG_RTL",
                type_descriptor: "Landroid/text/TextDirectionHeuristic;",
                value: StaticFieldValue::Dynamic(firststrong_rtl_ref),
            },
            StaticFieldSpec {
                name: "ANYRTL_LTR",
                type_descriptor: "Landroid/text/TextDirectionHeuristic;",
                value: StaticFieldValue::Dynamic(anyrtl_ltr_ref),
            },
            StaticFieldSpec {
                name: "LOCALE",
                type_descriptor: "Landroid/text/TextDirectionHeuristic;",
                value: StaticFieldValue::Dynamic(locale_ref),
            },
        ],
        instance_fields: &[],
        methods: &[],
    },
];

fn ltr_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/text/TextDirectionHeuristics;.LTR",
    )))
}

fn rtl_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/text/TextDirectionHeuristics;.RTL",
    )))
}

fn firststrong_ltr_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/text/TextDirectionHeuristics;.FIRSTSTRONG_LTR",
    )))
}

fn firststrong_rtl_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/text/TextDirectionHeuristics;.FIRSTSTRONG_RTL",
    )))
}

fn anyrtl_ltr_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/text/TextDirectionHeuristics;.ANYRTL_LTR",
    )))
}

fn locale_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/text/TextDirectionHeuristics;.LOCALE",
    )))
}
