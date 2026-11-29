use crate::framework::{FrameworkClassSpec, ACC_PUBLIC};

// cite: frameworks-base ImageButton.java#ImageButton
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/widget/ImageButton;",
    superclass: Some("Landroid/widget/ImageView;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[],
}];
