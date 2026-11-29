use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Bitmap.java#Bitmap, Config, createBitmap, prepareToDraw, getWidth, getHeight, getConfig
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Bitmap;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "createBitmap",
                proto: "(Landroid/util/DisplayMetrics;IILandroid/graphics/Bitmap$Config;ZLandroid/graphics/ColorSpace;)Landroid/graphics/Bitmap;",
                handler: create_bitmap,
            },
            MethodSpec {
                name: "prepareToDraw",
                proto: "()V",
                handler: prepare_to_draw,
            },
            MethodSpec {
                name: "getWidth",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getHeight",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getConfig",
                proto: "()Landroid/graphics/Bitmap$Config;",
                handler: get_config,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Bitmap$Config;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[
            "ALPHA_8",
            "RGB_565",
            "ARGB_4444",
            "ARGB_8888",
            "RGBA_F16",
            "HARDWARE",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn create_bitmap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .fw_bitmap_create_bitmap(invocation)
        .map(DexExecutionResult::Value))
}

fn prepare_to_draw(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .fw_bitmap_prepare_to_draw(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .fw_bitmap_get_dimension(invocation, call.method().name.as_str())
        .map(DexExecutionResult::Int))
}

fn get_config(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .fw_bitmap_get_config(invocation)
        .map(DexExecutionResult::Value))
}
