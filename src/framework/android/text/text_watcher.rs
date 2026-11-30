use crate::framework::{FrameworkClassSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC};

// cite: frameworks-base NoCopySpan.java#NoCopySpan
// cite: frameworks-base TextWatcher.java#TextWatcher
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/NoCopySpan;",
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
        descriptor: "Landroid/text/TextWatcher;",
        superclass: None,
        interfaces: &["Landroid/text/NoCopySpan;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];
