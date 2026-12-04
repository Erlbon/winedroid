use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::{FrameworkClassSpec, ACC_PUBLIC};

// cite: frameworks-base AndroidException.java#AndroidException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/util/AndroidException;",
    superclass: Some("Ljava/lang/Exception;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: THROWABLE_INIT_METHODS,
}];
