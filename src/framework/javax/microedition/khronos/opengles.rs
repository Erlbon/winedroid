use crate::framework::{FrameworkClassSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC};

// cite: frameworks-base com_google_android_gles_jni_GLImpl.cpp#glClear
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljavax/microedition/khronos/opengles/GL;",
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
        descriptor: "Ljavax/microedition/khronos/opengles/GL10;",
        superclass: None,
        interfaces: &["Ljavax/microedition/khronos/opengles/GL;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];
