use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base android_opengl_GLES20.cpp#glUniformMatrix4fv
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/opengl/Matrix;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "setIdentityM",
            proto: "([FI)V",
            handler: set_identity_m,
        },
        MethodSpec {
            name: "orthoM",
            proto: "([FIFFFFFF)V",
            handler: ortho_m,
        },
        MethodSpec {
            name: "frustumM",
            proto: "([FIFFFFFF)V",
            handler: frustum_m,
        },
        MethodSpec {
            name: "perspectiveM",
            proto: "([FIFFFF)V",
            handler: perspective_m,
        },
        MethodSpec {
            name: "setLookAtM",
            proto: "([FIFFFFFFFFF)V",
            handler: set_look_at_m,
        },
        MethodSpec {
            name: "translateM",
            proto: "([FIFFF)V",
            handler: translate_m_in_place,
        },
        MethodSpec {
            name: "translateM",
            proto: "([FI[FIFFF)V",
            handler: translate_m_copy,
        },
        MethodSpec {
            name: "scaleM",
            proto: "([FIFFF)V",
            handler: scale_m_in_place,
        },
        MethodSpec {
            name: "scaleM",
            proto: "([FI[FIFFF)V",
            handler: scale_m_copy,
        },
        MethodSpec {
            name: "setRotateM",
            proto: "([FIFFFF)V",
            handler: set_rotate_m,
        },
        MethodSpec {
            name: "rotateM",
            proto: "([FIFFFF)V",
            handler: rotate_m_in_place,
        },
        MethodSpec {
            name: "rotateM",
            proto: "([FI[FIFFFF)V",
            handler: rotate_m_copy,
        },
        MethodSpec {
            name: "multiplyMM",
            proto: "([FI[FI[FI)V",
            handler: multiply_mm,
        },
        MethodSpec {
            name: "multiplyMV",
            proto: "([FI[FI[FI)V",
            handler: multiply_mv,
        },
        MethodSpec {
            name: "transposeM",
            proto: "([FI[FI)V",
            handler: transpose_m,
        },
        MethodSpec {
            name: "invertM",
            proto: "([FI[FI)Z",
            handler: invert_m,
        },
    ],
}];

fn arg_f32(value: &DexValue) -> Option<f32> {
    match value {
        DexValue::Float(v) => Some(*v),
        DexValue::Int(bits) => Some(f32::from_bits(*bits as u32)),
        _ => None,
    }
}

fn read_mat16(call: &FrameworkCall<'_>, array: &DexValue, offset: i32) -> Option<[f32; 16]> {
    let off = usize::try_from(offset).ok()?;
    let len = call.vm().array_len(array)?;
    if off.checked_add(16)? > len {
        return None;
    }
    let mut m = [0.0f32; 16];
    for (i, slot) in m.iter_mut().enumerate() {
        *slot = call
            .vm()
            .array_get(array, off + i)
            .and_then(|v| arg_f32(&v))?;
    }
    Some(m)
}

fn write_mat16(call: &FrameworkCall<'_>, array: &DexValue, offset: i32, m: &[f32; 16]) -> bool {
    let Ok(off) = usize::try_from(offset) else {
        return false;
    };
    let Some(len) = call.vm().array_len(array) else {
        return false;
    };
    if off.saturating_add(16) > len {
        return false;
    }
    for (i, val) in m.iter().enumerate() {
        call.vm().array_set(array, off + i, DexValue::Float(*val));
    }
    true
}

fn mat_mul(lhs: &[f32; 16], rhs: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0f32;
            for k in 0..4 {
                sum += lhs[k * 4 + row] * rhs[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

fn rotation_matrix(angle_deg: f32, mut x: f32, mut y: f32, mut z: f32) -> [f32; 16] {
    let rad = angle_deg * (std::f32::consts::PI / 180.0);
    let s = rad.sin();
    let c = rad.cos();
    let mut rm = [0.0f32; 16];
    rm[3] = 0.0;
    rm[7] = 0.0;
    rm[11] = 0.0;
    rm[12] = 0.0;
    rm[13] = 0.0;
    rm[14] = 0.0;
    rm[15] = 1.0;
    if x == 1.0 && y == 0.0 && z == 0.0 {
        rm[5] = c;
        rm[10] = c;
        rm[6] = s;
        rm[9] = -s;
        rm[0] = 1.0;
    } else if x == 0.0 && y == 1.0 && z == 0.0 {
        rm[0] = c;
        rm[10] = c;
        rm[8] = s;
        rm[2] = -s;
        rm[5] = 1.0;
    } else if x == 0.0 && y == 0.0 && z == 1.0 {
        rm[0] = c;
        rm[5] = c;
        rm[1] = s;
        rm[4] = -s;
        rm[10] = 1.0;
    } else {
        let len = (x * x + y * y + z * z).sqrt();
        if len != 0.0 && len != 1.0 {
            let recip = 1.0 / len;
            x *= recip;
            y *= recip;
            z *= recip;
        }
        let nc = 1.0 - c;
        let xy = x * y;
        let yz = y * z;
        let zx = z * x;
        let xs = x * s;
        let ys = y * s;
        let zs = z * s;
        rm[0] = x * x * nc + c;
        rm[4] = xy * nc - zs;
        rm[8] = zx * nc + ys;
        rm[1] = xy * nc + zs;
        rm[5] = y * y * nc + c;
        rm[9] = yz * nc - xs;
        rm[2] = zx * nc - ys;
        rm[6] = yz * nc + xs;
        rm[10] = z * z * nc + c;
    }
    rm
}

fn set_identity_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset)]) = call.args() else {
        return Ok(None);
    };
    let identity = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    if !write_mat16(call, arr, *offset, &identity) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn ortho_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), l, r, b, t, n, f]) = call.args() else {
        return Ok(None);
    };
    let (Some(left), Some(right), Some(bottom), Some(top), Some(near), Some(far)) = (
        arg_f32(l),
        arg_f32(r),
        arg_f32(b),
        arg_f32(t),
        arg_f32(n),
        arg_f32(f),
    ) else {
        return Ok(None);
    };
    if left == right || bottom == top || near == far {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let r_width = 1.0 / (right - left);
    let r_height = 1.0 / (top - bottom);
    let r_depth = 1.0 / (far - near);
    let x = 2.0 * r_width;
    let y = 2.0 * r_height;
    let z = -2.0 * r_depth;
    let tx = -(right + left) * r_width;
    let ty = -(top + bottom) * r_height;
    let tz = -(far + near) * r_depth;
    let m = [
        x, 0.0, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, 0.0, z, 0.0, tx, ty, tz, 1.0,
    ];
    if !write_mat16(call, arr, *offset, &m) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn frustum_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), l, r, b, t, n, f]) = call.args() else {
        return Ok(None);
    };
    let (Some(left), Some(right), Some(bottom), Some(top), Some(near), Some(far)) = (
        arg_f32(l),
        arg_f32(r),
        arg_f32(b),
        arg_f32(t),
        arg_f32(n),
        arg_f32(f),
    ) else {
        return Ok(None);
    };
    if left == right || top == bottom || near == far || near <= 0.0 || far <= 0.0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let r_width = 1.0 / (right - left);
    let r_height = 1.0 / (top - bottom);
    let r_depth = 1.0 / (near - far);
    let m = [
        2.0 * near * r_width,
        0.0,
        0.0,
        0.0,
        0.0,
        2.0 * near * r_height,
        0.0,
        0.0,
        (right + left) * r_width,
        (top + bottom) * r_height,
        (far + near) * r_depth,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * r_depth,
        0.0,
    ];
    if !write_mat16(call, arr, *offset, &m) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn perspective_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), fovy_v, aspect_v, near_v, far_v]) = call.args() else {
        return Ok(None);
    };
    let (Some(fovy), Some(aspect), Some(z_near), Some(z_far)) = (
        arg_f32(fovy_v),
        arg_f32(aspect_v),
        arg_f32(near_v),
        arg_f32(far_v),
    ) else {
        return Ok(None);
    };
    let f = 1.0 / (fovy * (std::f32::consts::PI / 360.0)).tan();
    let range_reciprocal = 1.0 / (z_near - z_far);
    let m = [
        f / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        f,
        0.0,
        0.0,
        0.0,
        0.0,
        (z_far + z_near) * range_reciprocal,
        -1.0,
        0.0,
        0.0,
        2.0 * z_far * z_near * range_reciprocal,
        0.0,
    ];
    if !write_mat16(call, arr, *offset, &m) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_look_at_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), ex, ey, ez, cx, cy, cz, ux, uy, uz]) = call.args() else {
        return Ok(None);
    };
    let (
        Some(eye_x),
        Some(eye_y),
        Some(eye_z),
        Some(center_x),
        Some(center_y),
        Some(center_z),
        Some(up_x),
        Some(up_y),
        Some(up_z),
    ) = (
        arg_f32(ex),
        arg_f32(ey),
        arg_f32(ez),
        arg_f32(cx),
        arg_f32(cy),
        arg_f32(cz),
        arg_f32(ux),
        arg_f32(uy),
        arg_f32(uz),
    )
    else {
        return Ok(None);
    };
    let mut fx = center_x - eye_x;
    let mut fy = center_y - eye_y;
    let mut fz = center_z - eye_z;
    let rlf = 1.0 / (fx * fx + fy * fy + fz * fz).sqrt();
    fx *= rlf;
    fy *= rlf;
    fz *= rlf;
    let mut sx = fy * up_z - fz * up_y;
    let mut sy = fz * up_x - fx * up_z;
    let mut sz = fx * up_y - fy * up_x;
    let rls = 1.0 / (sx * sx + sy * sy + sz * sz).sqrt();
    sx *= rls;
    sy *= rls;
    sz *= rls;
    let ux2 = sy * fz - sz * fy;
    let uy2 = sz * fx - sx * fz;
    let uz2 = sx * fy - sy * fx;
    let rot = [
        sx, ux2, -fx, 0.0, sy, uy2, -fy, 0.0, sz, uz2, -fz, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let mut m = rot;
    for i in 0..4 {
        m[12 + i] += m[i] * (-eye_x) + m[4 + i] * (-eye_y) + m[8 + i] * (-eye_z);
    }
    if !write_mat16(call, arr, *offset, &m) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn translate_m_in_place(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), xv, yv, zv]) = call.args() else {
        return Ok(None);
    };
    let (Some(x), Some(y), Some(z)) = (arg_f32(xv), arg_f32(yv), arg_f32(zv)) else {
        return Ok(None);
    };
    let Some(mut m) = read_mat16(call, arr, *offset) else {
        return Ok(None);
    };
    for i in 0..4 {
        m[12 + i] += m[i] * x + m[4 + i] * y + m[8 + i] * z;
    }
    write_mat16(call, arr, *offset, &m);
    Ok(Some(DexExecutionResult::Void))
}

fn translate_m_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([tm, DexValue::Int(tm_off), src, DexValue::Int(src_off), xv, yv, zv]) = call.args()
    else {
        return Ok(None);
    };
    let (Some(x), Some(y), Some(z)) = (arg_f32(xv), arg_f32(yv), arg_f32(zv)) else {
        return Ok(None);
    };
    let Some(mut m) = read_mat16(call, src, *src_off) else {
        return Ok(None);
    };
    for i in 0..4 {
        m[12 + i] += m[i] * x + m[4 + i] * y + m[8 + i] * z;
    }
    write_mat16(call, tm, *tm_off, &m);
    Ok(Some(DexExecutionResult::Void))
}

fn scale_m_in_place(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), xv, yv, zv]) = call.args() else {
        return Ok(None);
    };
    let (Some(x), Some(y), Some(z)) = (arg_f32(xv), arg_f32(yv), arg_f32(zv)) else {
        return Ok(None);
    };
    let Some(mut m) = read_mat16(call, arr, *offset) else {
        return Ok(None);
    };
    for i in 0..4 {
        m[i] *= x;
        m[4 + i] *= y;
        m[8 + i] *= z;
    }
    write_mat16(call, arr, *offset, &m);
    Ok(Some(DexExecutionResult::Void))
}

fn scale_m_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([sm, DexValue::Int(sm_off), src, DexValue::Int(src_off), xv, yv, zv]) = call.args()
    else {
        return Ok(None);
    };
    let (Some(x), Some(y), Some(z)) = (arg_f32(xv), arg_f32(yv), arg_f32(zv)) else {
        return Ok(None);
    };
    let Some(mut m) = read_mat16(call, src, *src_off) else {
        return Ok(None);
    };
    for i in 0..4 {
        m[i] *= x;
        m[4 + i] *= y;
        m[8 + i] *= z;
    }
    write_mat16(call, sm, *sm_off, &m);
    Ok(Some(DexExecutionResult::Void))
}

fn set_rotate_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), av, xv, yv, zv]) = call.args() else {
        return Ok(None);
    };
    let (Some(a), Some(x), Some(y), Some(z)) = (arg_f32(av), arg_f32(xv), arg_f32(yv), arg_f32(zv))
    else {
        return Ok(None);
    };
    let rm = rotation_matrix(a, x, y, z);
    if !write_mat16(call, arr, *offset, &rm) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn rotate_m_in_place(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arr, DexValue::Int(offset), av, xv, yv, zv]) = call.args() else {
        return Ok(None);
    };
    let (Some(a), Some(x), Some(y), Some(z)) = (arg_f32(av), arg_f32(xv), arg_f32(yv), arg_f32(zv))
    else {
        return Ok(None);
    };
    let Some(lhs) = read_mat16(call, arr, *offset) else {
        return Ok(None);
    };
    let rm = rotation_matrix(a, x, y, z);
    let out = mat_mul(&lhs, &rm);
    write_mat16(call, arr, *offset, &out);
    Ok(Some(DexExecutionResult::Void))
}

fn rotate_m_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([rm_arr, DexValue::Int(rm_off), m_arr, DexValue::Int(m_off), av, xv, yv, zv]) =
        call.args()
    else {
        return Ok(None);
    };
    let (Some(a), Some(x), Some(y), Some(z)) = (arg_f32(av), arg_f32(xv), arg_f32(yv), arg_f32(zv))
    else {
        return Ok(None);
    };
    let Some(lhs) = read_mat16(call, m_arr, *m_off) else {
        return Ok(None);
    };
    let rm = rotation_matrix(a, x, y, z);
    let out = mat_mul(&lhs, &rm);
    write_mat16(call, rm_arr, *rm_off, &out);
    Ok(Some(DexExecutionResult::Void))
}

fn multiply_mm(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [result, DexValue::Int(res_off), lhs_arr, DexValue::Int(lhs_off), rhs_arr, DexValue::Int(rhs_off)],
    ) = call.args()
    else {
        return Ok(None);
    };
    let Some(lhs) = read_mat16(call, lhs_arr, *lhs_off) else {
        return Ok(None);
    };
    let Some(rhs) = read_mat16(call, rhs_arr, *rhs_off) else {
        return Ok(None);
    };
    let out = mat_mul(&lhs, &rhs);
    if !write_mat16(call, result, *res_off, &out) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn multiply_mv(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [result, DexValue::Int(res_off), lhs_arr, DexValue::Int(lhs_off), rhs_arr, DexValue::Int(rhs_off)],
    ) = call.args()
    else {
        return Ok(None);
    };
    let Some(lhs) = read_mat16(call, lhs_arr, *lhs_off) else {
        return Ok(None);
    };
    let Ok(r_off) = usize::try_from(*rhs_off) else {
        return Ok(None);
    };
    let Ok(o_off) = usize::try_from(*res_off) else {
        return Ok(None);
    };
    let mut rhs = [0.0f32; 4];
    for i in 0..4 {
        rhs[i] = match call
            .vm()
            .array_get(rhs_arr, r_off + i)
            .and_then(|v| arg_f32(&v))
        {
            Some(v) => v,
            None => return Ok(None),
        };
    }
    for row in 0..4 {
        let val = lhs[row] * rhs[0]
            + lhs[4 + row] * rhs[1]
            + lhs[8 + row] * rhs[2]
            + lhs[12 + row] * rhs[3];
        call.vm()
            .array_set(result, o_off + row, DexValue::Float(val));
    }
    Ok(Some(DexExecutionResult::Void))
}

fn transpose_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([dst, DexValue::Int(dst_off), src, DexValue::Int(src_off)]) = call.args() else {
        return Ok(None);
    };
    let Some(m) = read_mat16(call, src, *src_off) else {
        return Ok(None);
    };
    let mut t = [0.0f32; 16];
    for r in 0..4 {
        for c in 0..4 {
            t[c * 4 + r] = m[r * 4 + c];
        }
    }
    if !write_mat16(call, dst, *dst_off, &t) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn invert_m(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([dst, DexValue::Int(dst_off), src, DexValue::Int(src_off)]) = call.args() else {
        return Ok(None);
    };
    let Some(raw) = read_mat16(call, src, *src_off) else {
        return Ok(None);
    };
    let mut m = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[r * 4 + c] = raw[c * 4 + r];
        }
    }
    let atmp0 = m[10] * m[15];
    let atmp1 = m[11] * m[14];
    let atmp2 = m[9] * m[15];
    let atmp3 = m[11] * m[13];
    let atmp4 = m[9] * m[14];
    let atmp5 = m[10] * m[13];
    let atmp6 = m[8] * m[15];
    let atmp7 = m[11] * m[12];
    let atmp8 = m[8] * m[14];
    let atmp9 = m[10] * m[12];
    let atmp10 = m[8] * m[13];
    let atmp11 = m[9] * m[12];

    let d0 =
        (atmp0 * m[5] + atmp3 * m[6] + atmp4 * m[7]) - (atmp1 * m[5] + atmp2 * m[6] + atmp5 * m[7]);
    let d1 =
        (atmp1 * m[4] + atmp6 * m[6] + atmp9 * m[7]) - (atmp0 * m[4] + atmp7 * m[6] + atmp8 * m[7]);
    let d2 = (atmp2 * m[4] + atmp7 * m[5] + atmp10 * m[7])
        - (atmp3 * m[4] + atmp6 * m[5] + atmp11 * m[7]);
    let d3 = (atmp5 * m[4] + atmp8 * m[5] + atmp11 * m[6])
        - (atmp4 * m[4] + atmp9 * m[5] + atmp10 * m[6]);

    let det = m[0] * d0 + m[1] * d1 + m[2] * d2 + m[3] * d3;
    if det == 0.0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let inv_det = 1.0 / det;

    let d4 =
        (atmp1 * m[1] + atmp2 * m[2] + atmp5 * m[3]) - (atmp0 * m[1] + atmp3 * m[2] + atmp4 * m[3]);
    let d5 =
        (atmp0 * m[0] + atmp7 * m[2] + atmp8 * m[3]) - (atmp1 * m[0] + atmp6 * m[2] + atmp9 * m[3]);
    let d6 = (atmp3 * m[0] + atmp6 * m[1] + atmp11 * m[3])
        - (atmp2 * m[0] + atmp7 * m[1] + atmp10 * m[3]);
    let d7 = (atmp4 * m[0] + atmp9 * m[1] + atmp10 * m[2])
        - (atmp5 * m[0] + atmp8 * m[1] + atmp11 * m[2]);

    let btmp0 = m[2] * m[7];
    let btmp1 = m[3] * m[6];
    let btmp2 = m[1] * m[7];
    let btmp3 = m[3] * m[5];
    let btmp4 = m[1] * m[6];
    let btmp5 = m[2] * m[5];
    let btmp6 = m[0] * m[7];
    let btmp7 = m[3] * m[4];
    let btmp8 = m[0] * m[6];
    let btmp9 = m[2] * m[4];
    let btmp10 = m[0] * m[5];
    let btmp11 = m[1] * m[4];

    let d8 = (btmp0 * m[13] + btmp3 * m[14] + btmp4 * m[15])
        - (btmp1 * m[13] + btmp2 * m[14] + btmp5 * m[15]);
    let d9 = (btmp1 * m[12] + btmp6 * m[14] + btmp9 * m[15])
        - (btmp0 * m[12] + btmp7 * m[14] + btmp8 * m[15]);
    let d10 = (btmp2 * m[12] + btmp7 * m[13] + btmp10 * m[15])
        - (btmp3 * m[12] + btmp6 * m[13] + btmp11 * m[15]);
    let d11 = (btmp5 * m[12] + btmp8 * m[13] + btmp11 * m[14])
        - (btmp4 * m[12] + btmp9 * m[13] + btmp10 * m[14]);

    let d12 = (btmp2 * m[10] + btmp5 * m[11] + btmp1 * m[9])
        - (btmp4 * m[11] + btmp0 * m[9] + btmp3 * m[10]);
    let d13 = (btmp8 * m[11] + btmp0 * m[8] + btmp7 * m[10])
        - (btmp6 * m[10] + btmp9 * m[11] + btmp1 * m[8]);
    let d14 = (btmp6 * m[9] + btmp11 * m[11] + btmp3 * m[8])
        - (btmp10 * m[11] + btmp2 * m[8] + btmp7 * m[9]);
    let d15 = (btmp10 * m[10] + btmp4 * m[8] + btmp9 * m[9])
        - (btmp8 * m[9] + btmp11 * m[10] + btmp5 * m[8]);

    let inv = [
        d0 * inv_det,
        d1 * inv_det,
        d2 * inv_det,
        d3 * inv_det,
        d4 * inv_det,
        d5 * inv_det,
        d6 * inv_det,
        d7 * inv_det,
        d8 * inv_det,
        d9 * inv_det,
        d10 * inv_det,
        d11 * inv_det,
        d12 * inv_det,
        d13 * inv_det,
        d14 * inv_det,
        d15 * inv_det,
    ];
    write_mat16(call, dst, *dst_off, &inv);
    Ok(Some(DexExecutionResult::Int(1)))
}
