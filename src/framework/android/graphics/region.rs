use crate::framework::{FrameworkClassSpec, ACC_ENUM, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Region.java#Region, Op
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Region;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Region$Op;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "DIFFERENCE",
            "INTERSECT",
            "UNION",
            "XOR",
            "REVERSE_DIFFERENCE",
            "REPLACE",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];
