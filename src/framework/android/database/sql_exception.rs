use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::{FrameworkClassSpec, ACC_PUBLIC};

// cite: frameworks-base SQLException.java#SQLException
// cite: frameworks-base SQLiteException.java#SQLiteException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/database/SQLException;",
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
        descriptor: "Landroid/database/sqlite/SQLiteException;",
        superclass: Some("Landroid/database/SQLException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
];
