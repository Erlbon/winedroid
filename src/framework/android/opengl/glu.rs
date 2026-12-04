use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::opengl::gles20::arg_f32;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};
use crate::gles2::gles1::{mat4_invert, mat4_mul, mat4_mul_vec4};

// cite: frameworks-base com_google_android_gles_jni_GLImpl.cpp#glFrustumf, glOrthof, glMultMatrixf, glTranslatef
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/opengl/GLU;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "gluPerspective",
            proto: "(Ljavax/microedition/khronos/opengles/GL10;FFFF)V",
            handler: glu_perspective,
        },
        MethodSpec {
            name: "gluLookAt",
            proto: "(Ljavax/microedition/khronos/opengles/GL10;FFFFFFFFF)V",
            handler: glu_look_at,
        },
        MethodSpec {
            name: "gluOrtho2D",
            proto: "(Ljavax/microedition/khronos/opengles/GL10;FFFF)V",
            handler: glu_ortho_2d,
        },
        MethodSpec {
            name: "gluProject",
            proto: "(FFF[FI[FI[II[FI)I",
            handler: glu_project,
        },
        MethodSpec {
            name: "gluUnProject",
            proto: "(FFF[FI[FI[II[FI)I",
            handler: glu_unproject,
        },
        MethodSpec {
            name: "gluErrorString",
            proto: "(I)Ljava/lang/String;",
            handler: glu_error_string,
        },
    ],
}];

fn glu_perspective(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_gl, fovy, aspect, z_near, z_far]) = call.args() else {
        return Ok(None);
    };
    let (Some(fovy), Some(aspect), Some(z_near), Some(z_far)) = (
        arg_f32(fovy),
        arg_f32(aspect),
        arg_f32(z_near),
        arg_f32(z_far),
    ) else {
        return Ok(None);
    };
    call.gles_mut()
        .active_context_mut()
        .gles1
        .perspective(fovy, aspect, z_near, z_far);
    Ok(Some(DexExecutionResult::Void))
}

fn glu_look_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_gl, ex, ey, ez, cx, cy, cz, ux, uy, uz]) = call.args() else {
        return Ok(None);
    };
    let (Some(ex), Some(ey), Some(ez), Some(cx), Some(cy), Some(cz), Some(ux), Some(uy), Some(uz)) = (
        arg_f32(ex),
        arg_f32(ey),
        arg_f32(ez),
        arg_f32(cx),
        arg_f32(cy),
        arg_f32(cz),
        arg_f32(ux),
        arg_f32(uy),
        arg_f32(uz),
    ) else {
        return Ok(None);
    };
    call.gles_mut()
        .active_context_mut()
        .gles1
        .look_at(ex, ey, ez, cx, cy, cz, ux, uy, uz);
    Ok(Some(DexExecutionResult::Void))
}

fn glu_ortho_2d(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_gl, lv, rv, bv, tv]) = call.args() else {
        return Ok(None);
    };
    let (Some(l), Some(r), Some(b), Some(t)) = (arg_f32(lv), arg_f32(rv), arg_f32(bv), arg_f32(tv))
    else {
        return Ok(None);
    };
    call.gles_mut()
        .active_context_mut()
        .gles1
        .orthof(l, r, b, t, -1.0, 1.0);
    Ok(Some(DexExecutionResult::Void))
}

fn read_mat4(call: &FrameworkCall<'_>, arr: &DexValue, offset: i32) -> Option<[f32; 16]> {
    let off = usize::try_from(offset).ok()?;
    let mut m = [0.0f32; 16];
    for (i, slot) in m.iter_mut().enumerate() {
        *slot = call
            .vm()
            .array_get(arr, off + i)
            .and_then(|v| arg_f32(&v))
            .unwrap_or(0.0);
    }
    Some(m)
}

fn read_viewport(call: &FrameworkCall<'_>, arr: &DexValue, offset: i32) -> Option<[f32; 4]> {
    let off = usize::try_from(offset).ok()?;
    let mut vp = [0.0f32; 4];
    for (i, slot) in vp.iter_mut().enumerate() {
        *slot = match call.vm().array_get(arr, off + i) {
            Some(DexValue::Int(v)) => v as f32,
            _ => 0.0,
        };
    }
    Some(vp)
}

fn glu_project(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [ox, oy, oz, model_arr, DexValue::Int(model_off), proj_arr, DexValue::Int(proj_off), view_arr, DexValue::Int(view_off), win_arr, DexValue::Int(win_off)],
    ) = call.args()
    else {
        return Ok(None);
    };
    let (Some(ox), Some(oy), Some(oz)) = (arg_f32(ox), arg_f32(oy), arg_f32(oz)) else {
        return Ok(None);
    };
    let (Some(model), Some(proj), Some(view), Ok(out_off)) = (
        read_mat4(call, model_arr, *model_off),
        read_mat4(call, proj_arr, *proj_off),
        read_viewport(call, view_arr, *view_off),
        usize::try_from(*win_off),
    ) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let mvp = mat4_mul(proj, model);
    let clip = mat4_mul_vec4(mvp, [ox, oy, oz, 1.0]);
    if clip[3].abs() < 1e-12 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let inv_w = 1.0 / clip[3];
    let wx = view[0] + view[2] * (clip[0] * inv_w * 0.5 + 0.5);
    let wy = view[1] + view[3] * (clip[1] * inv_w * 0.5 + 0.5);
    let wz = clip[2] * inv_w * 0.5 + 0.5;
    let len = call.vm().array_len(win_arr).unwrap_or(0);
    if out_off + 2 < len {
        call.vm().array_set(win_arr, out_off, DexValue::Float(wx));
        call.vm()
            .array_set(win_arr, out_off + 1, DexValue::Float(wy));
        call.vm()
            .array_set(win_arr, out_off + 2, DexValue::Float(wz));
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn glu_unproject(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [wx, wy, wz, model_arr, DexValue::Int(model_off), proj_arr, DexValue::Int(proj_off), view_arr, DexValue::Int(view_off), obj_arr, DexValue::Int(obj_off)],
    ) = call.args()
    else {
        return Ok(None);
    };
    let (Some(wx), Some(wy), Some(wz)) = (arg_f32(wx), arg_f32(wy), arg_f32(wz)) else {
        return Ok(None);
    };
    let (Some(model), Some(proj), Some(view), Ok(out_off)) = (
        read_mat4(call, model_arr, *model_off),
        read_mat4(call, proj_arr, *proj_off),
        read_viewport(call, view_arr, *view_off),
        usize::try_from(*obj_off),
    ) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if view[2].abs() < 1e-12 || view[3].abs() < 1e-12 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let Some(inv) = mat4_invert(mat4_mul(proj, model)) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let ndc = [
        2.0 * (wx - view[0]) / view[2] - 1.0,
        2.0 * (wy - view[1]) / view[3] - 1.0,
        2.0 * wz - 1.0,
        1.0,
    ];
    let obj = mat4_mul_vec4(inv, ndc);
    if obj[3].abs() < 1e-12 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let len = call.vm().array_len(obj_arr).unwrap_or(0);
    if out_off + 3 < len {
        call.vm()
            .array_set(obj_arr, out_off, DexValue::Float(obj[0]));
        call.vm()
            .array_set(obj_arr, out_off + 1, DexValue::Float(obj[1]));
        call.vm()
            .array_set(obj_arr, out_off + 2, DexValue::Float(obj[2]));
        call.vm()
            .array_set(obj_arr, out_off + 3, DexValue::Float(obj[3]));
    } else if out_off + 2 < len {
        let inv_w = 1.0 / obj[3];
        call.vm()
            .array_set(obj_arr, out_off, DexValue::Float(obj[0] * inv_w));
        call.vm()
            .array_set(obj_arr, out_off + 1, DexValue::Float(obj[1] * inv_w));
        call.vm()
            .array_set(obj_arr, out_off + 2, DexValue::Float(obj[2] * inv_w));
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn glu_error_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(err)]) = call.args() else {
        return Ok(None);
    };
    let s = match *err {
        0 => "no error",
        0x0500 => "invalid enum",
        0x0501 => "invalid value",
        0x0502 => "invalid operation",
        0x0503 => "stack overflow",
        0x0504 => "stack underflow",
        0x0505 => "out of memory",
        _ => return Ok(Some(DexExecutionResult::Value(DexValue::Null))),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        s,
    )))))
}
