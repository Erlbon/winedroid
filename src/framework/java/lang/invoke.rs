use crate::framework::{FrameworkClassSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC};

// cite: libcore TypeDescriptor.java#TypeDescriptor, OfField
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/invoke/TypeDescriptor;",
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
        descriptor: "Ljava/lang/invoke/TypeDescriptor$OfField;",
        superclass: None,
        interfaces: &["Ljava/lang/invoke/TypeDescriptor;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];
