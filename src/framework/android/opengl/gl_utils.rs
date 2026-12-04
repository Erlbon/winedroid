use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::graphics::bitmap::ensure_bitmap_pixels;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};
use crate::gles2::context::{GL_RGBA, GL_UNSIGNED_BYTE};

// cite: frameworks-base util.cpp#util_texImage2D, util_texSubImage2D
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/opengl/GLUtils;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "texImage2D",
            proto: "(IILandroid/graphics/Bitmap;I)V",
            handler: tex_image_2d,
        },
        MethodSpec {
            name: "texImage2D",
            proto: "(IIILandroid/graphics/Bitmap;I)V",
            handler: tex_image_2d_with_format,
        },
        MethodSpec {
            name: "texImage2D",
            proto: "(IIILandroid/graphics/Bitmap;II)V",
            handler: tex_image_2d_with_format_type,
        },
        MethodSpec {
            name: "texSubImage2D",
            proto: "(IIIILandroid/graphics/Bitmap;)V",
            handler: tex_sub_image_2d,
        },
        MethodSpec {
            name: "texSubImage2D",
            proto: "(IIIILandroid/graphics/Bitmap;II)V",
            handler: tex_sub_image_2d_with_format_type,
        },
    ],
}];

fn argb_to_rgba_bytes(argb: &[u32]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(argb.len() * 4);
    for &px in argb {
        let a = ((px >> 24) & 0xFF) as u8;
        let r = ((px >> 16) & 0xFF) as u8;
        let g = ((px >> 8) & 0xFF) as u8;
        let b = (px & 0xFF) as u8;
        rgba.extend_from_slice(&[r, g, b, a]);
    }
    rgba
}

fn tex_image_2d_impl(call: &FrameworkCall<'_>, target: i32, bitmap: &DexValue) {
    let Some((width, height, argb)) = ensure_bitmap_pixels(call, bitmap) else {
        return;
    };
    let rgba = argb_to_rgba_bytes(&argb);
    call.gles_mut().active_context_mut().tex_image_2d(
        target as u32,
        width,
        height,
        GL_RGBA,
        GL_UNSIGNED_BYTE,
        Some(&rgba),
    );
}

fn tex_sub_image_2d_impl(
    call: &FrameworkCall<'_>,
    target: i32,
    xoffset: i32,
    yoffset: i32,
    bitmap: &DexValue,
) {
    let Some((width, height, argb)) = ensure_bitmap_pixels(call, bitmap) else {
        return;
    };
    let rgba = argb_to_rgba_bytes(&argb);
    call.gles_mut().active_context_mut().tex_sub_image_2d_rgba(
        target as u32,
        xoffset.max(0) as u32,
        yoffset.max(0) as u32,
        width,
        height,
        &rgba,
    );
}

fn tex_image_2d(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(target), DexValue::Int(_level), bitmap, DexValue::Int(_border)]) =
        call.args()
    else {
        return Ok(None);
    };
    tex_image_2d_impl(call, *target, bitmap);
    Ok(Some(DexExecutionResult::Void))
}

fn tex_image_2d_with_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [DexValue::Int(target), DexValue::Int(_level), DexValue::Int(_fmt), bitmap, DexValue::Int(_border)],
    ) = call.args()
    else {
        return Ok(None);
    };
    tex_image_2d_impl(call, *target, bitmap);
    Ok(Some(DexExecutionResult::Void))
}

fn tex_image_2d_with_format_type(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(
        [DexValue::Int(target), DexValue::Int(_level), DexValue::Int(_fmt), bitmap, DexValue::Int(_ty), DexValue::Int(_border)],
    ) = call.args()
    else {
        return Ok(None);
    };
    tex_image_2d_impl(call, *target, bitmap);
    Ok(Some(DexExecutionResult::Void))
}

fn tex_sub_image_2d(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [DexValue::Int(target), DexValue::Int(_level), DexValue::Int(xoffset), DexValue::Int(yoffset), bitmap],
    ) = call.args()
    else {
        return Ok(None);
    };
    tex_sub_image_2d_impl(call, *target, *xoffset, *yoffset, bitmap);
    Ok(Some(DexExecutionResult::Void))
}

fn tex_sub_image_2d_with_format_type(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(
        [DexValue::Int(target), DexValue::Int(_level), DexValue::Int(xoffset), DexValue::Int(yoffset), bitmap, DexValue::Int(_fmt), DexValue::Int(_ty)],
    ) = call.args()
    else {
        return Ok(None);
    };
    tex_sub_image_2d_impl(call, *target, *xoffset, *yoffset, bitmap);
    Ok(Some(DexExecutionResult::Void))
}
