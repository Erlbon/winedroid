use std::collections::HashMap;
use std::sync::Arc;

use super::glsl::{EvalEnv, FastFragProgram, GlslVal, ShaderAst};

pub(crate) const GL_NEAREST: u32 = 0x2600;
pub(crate) const GL_LINEAR: u32 = 0x2601;
pub(crate) const GL_REPEAT: u32 = 0x2901;
pub(crate) const GL_CLAMP_TO_EDGE: u32 = 0x812F;
pub(crate) const GL_MIRRORED_REPEAT: u32 = 0x8370;

pub(crate) const GL_ZERO: u32 = 0;
pub(crate) const GL_ONE: u32 = 1;
pub(crate) const GL_SRC_COLOR: u32 = 0x0300;
pub(crate) const GL_ONE_MINUS_SRC_COLOR: u32 = 0x0301;
pub(crate) const GL_SRC_ALPHA: u32 = 0x0302;
pub(crate) const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
pub(crate) const GL_DST_ALPHA: u32 = 0x0304;
pub(crate) const GL_ONE_MINUS_DST_ALPHA: u32 = 0x0305;
pub(crate) const GL_DST_COLOR: u32 = 0x0306;
pub(crate) const GL_ONE_MINUS_DST_COLOR: u32 = 0x0307;

pub(crate) const GL_CW: u32 = 0x0900;
pub(crate) const GL_CCW: u32 = 0x0901;

pub(crate) const GL_FRONT: u32 = 0x0404;
pub(crate) const GL_BACK: u32 = 0x0405;
pub(crate) const GL_FRONT_AND_BACK: u32 = 0x0408;

pub(crate) const GL_NEVER: u32 = 0x0200;
pub(crate) const GL_LESS: u32 = 0x0201;
pub(crate) const GL_EQUAL: u32 = 0x0202;
pub(crate) const GL_LEQUAL: u32 = 0x0203;
pub(crate) const GL_GREATER: u32 = 0x0204;
pub(crate) const GL_NOTEQUAL: u32 = 0x0205;
pub(crate) const GL_GEQUAL: u32 = 0x0206;
pub(crate) const GL_ALWAYS: u32 = 0x0207;

#[derive(Debug, Clone)]
pub(crate) struct Texture2D {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    pub(crate) min_filter: u32,
    pub(crate) mag_filter: u32,
    pub(crate) wrap_s: u32,
    pub(crate) wrap_t: u32,
}

impl Texture2D {
    pub(crate) fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            rgba: Vec::new(),
            min_filter: GL_NEAREST,
            mag_filter: GL_LINEAR,
            wrap_s: GL_REPEAT,
            wrap_t: GL_REPEAT,
        }
    }

    pub(crate) fn alloc(&mut self, width: u32, height: u32, rgba: Option<Vec<u8>>) {
        self.width = width;
        self.height = height;
        let expected = (width as usize)
            .saturating_mul(height as usize)
            .saturating_mul(4);
        match rgba {
            Some(mut data) => {
                data.resize(expected, 0);
                self.rgba = data;
            }
            None => {
                self.rgba = vec![0u8; expected];
            }
        }
    }

    pub(crate) fn sub_image(&mut self, x: u32, y: u32, w: u32, h: u32, src_rgba: &[u8]) {
        if self.width == 0 || self.height == 0 || w == 0 || h == 0 {
            return;
        }
        let max_y = h.min(self.height.saturating_sub(y));
        let max_x = w.min(self.width.saturating_sub(x));
        for row in 0..max_y {
            let src_start = (row as usize) * (w as usize) * 4;
            let dst_start = (((y + row) as usize) * (self.width as usize) + (x as usize)) * 4;
            let copy_bytes = (max_x as usize) * 4;
            if src_start + copy_bytes <= src_rgba.len() && dst_start + copy_bytes <= self.rgba.len()
            {
                self.rgba[dst_start..dst_start + copy_bytes]
                    .copy_from_slice(&src_rgba[src_start..src_start + copy_bytes]);
            }
        }
    }

    #[inline]
    fn wrap_coord(coord: f32, mode: u32) -> f32 {
        match mode {
            GL_CLAMP_TO_EDGE => coord.clamp(0.0, 1.0),
            GL_MIRRORED_REPEAT => {
                let fl = coord.floor() as i32;
                let frac = coord - coord.floor();
                if fl & 1 == 0 {
                    frac
                } else {
                    1.0 - frac
                }
            }
            _ => coord - coord.floor(),
        }
    }

    #[inline]
    fn fetch_texel(&self, tx: u32, ty: u32) -> [f32; 4] {
        let idx = ((ty as usize) * (self.width as usize) + (tx as usize)) * 4;
        let inv = 1.0 / 255.0;
        [
            f32::from(self.rgba[idx]) * inv,
            f32::from(self.rgba[idx + 1]) * inv,
            f32::from(self.rgba[idx + 2]) * inv,
            f32::from(self.rgba[idx + 3]) * inv,
        ]
    }

    #[inline]
    pub(crate) fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 || self.rgba.is_empty() {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let wu = Self::wrap_coord(u, self.wrap_s);
        let wv = Self::wrap_coord(v, self.wrap_t);
        if self.mag_filter == GL_LINEAR || self.min_filter == GL_LINEAR {
            let fx = wu * (self.width as f32) - 0.5;
            let fy = wv * (self.height as f32) - 0.5;
            let x0 = fx.floor() as i32;
            let y0 = fy.floor() as i32;
            let tx = fx - (x0 as f32);
            let ty = fy - (y0 as f32);
            let w_max = (self.width - 1) as i32;
            let h_max = (self.height - 1) as i32;
            let ix0 = x0.clamp(0, w_max) as u32;
            let iy0 = y0.clamp(0, h_max) as u32;
            let ix1 = (x0 + 1).clamp(0, w_max) as u32;
            let iy1 = (y0 + 1).clamp(0, h_max) as u32;
            let c00 = self.fetch_texel(ix0, iy0);
            let c10 = self.fetch_texel(ix1, iy0);
            let c01 = self.fetch_texel(ix0, iy1);
            let c11 = self.fetch_texel(ix1, iy1);
            let mut out = [0.0f32; 4];
            for i in 0..4 {
                let top = c00[i] + (c10[i] - c00[i]) * tx;
                let bot = c01[i] + (c11[i] - c01[i]) * tx;
                out[i] = top + (bot - top) * ty;
            }
            out
        } else {
            let tx = ((wu * (self.width as f32)).floor() as i32).clamp(0, (self.width - 1) as i32)
                as u32;
            let ty = ((wv * (self.height as f32)).floor() as i32).clamp(0, (self.height - 1) as i32)
                as u32;
            self.fetch_texel(tx, ty)
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ShadedVertex {
    pub(crate) clip_pos: [f32; 4],
    pub(crate) varyings: Vec<(String, [f32; 4], u8)>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RasterState {
    pub(crate) viewport: [i32; 4],
    pub(crate) scissor_enabled: bool,
    pub(crate) scissor: [i32; 4],
    pub(crate) depth_test: bool,
    pub(crate) depth_mask: bool,
    pub(crate) depth_func: u32,
    pub(crate) depth_near: f32,
    pub(crate) depth_far: f32,
    pub(crate) blend_enabled: bool,
    pub(crate) blend_src_rgb: u32,
    pub(crate) blend_dst_rgb: u32,
    pub(crate) blend_src_alpha: u32,
    pub(crate) blend_dst_alpha: u32,
    pub(crate) cull_enabled: bool,
    pub(crate) cull_mode: u32,
    pub(crate) front_face_ccw: bool,
    pub(crate) alpha_test: bool,
    pub(crate) alpha_func: u32,
    pub(crate) alpha_ref: f32,
}

pub(crate) struct Framebuffer {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) color: Vec<u8>,
    pub(crate) depth: Vec<f32>,
}

impl Framebuffer {
    pub(crate) fn new(width: u32, height: u32) -> Self {
        let pixels = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            color: vec![0u8; pixels.saturating_mul(4)],
            depth: vec![1.0f32; pixels],
        }
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        *self = Self::new(width, height);
    }

    pub(crate) fn clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        let px = [
            (r.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (g.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (b.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        ];
        for chunk in self.color.chunks_exact_mut(4) {
            chunk.copy_from_slice(&px);
        }
    }

    pub(crate) fn clear_depth(&mut self, value: f32) {
        self.depth.fill(value.clamp(0.0, 1.0));
    }

    pub(crate) fn snapshot_top_down_rgba(&self) -> Arc<[u8]> {
        let w = self.width as usize;
        let h = self.height as usize;
        let row_bytes = w * 4;
        let mut flipped = vec![0u8; row_bytes * h];
        for y in 0..h {
            let src_row = (h - 1 - y) * row_bytes;
            let dst_row = y * row_bytes;
            flipped[dst_row..dst_row + row_bytes]
                .copy_from_slice(&self.color[src_row..src_row + row_bytes]);
        }
        Arc::from(flipped)
    }

    #[inline]
    fn write_pixel(&mut self, x: u32, y: u32, z: f32, src: [f32; 4], state: &RasterState) {
        if state.alpha_test && !compare_passes(src[3], state.alpha_ref, state.alpha_func) {
            return;
        }
        let p_idx = (y as usize) * (self.width as usize) + (x as usize);
        if state.depth_test {
            if !compare_passes(z, self.depth[p_idx], state.depth_func) {
                return;
            }
            if state.depth_mask {
                self.depth[p_idx] = z;
            }
        }
        let c_idx = p_idx * 4;
        let out = if state.blend_enabled {
            let inv = 1.0 / 255.0;
            let dst = [
                f32::from(self.color[c_idx]) * inv,
                f32::from(self.color[c_idx + 1]) * inv,
                f32::from(self.color[c_idx + 2]) * inv,
                f32::from(self.color[c_idx + 3]) * inv,
            ];
            let s_rgb = blend_factor(state.blend_src_rgb, src, dst);
            let d_rgb = blend_factor(state.blend_dst_rgb, src, dst);
            let s_a = blend_factor(state.blend_src_alpha, src, dst)[3];
            let d_a = blend_factor(state.blend_dst_alpha, src, dst)[3];
            [
                src[0] * s_rgb[0] + dst[0] * d_rgb[0],
                src[1] * s_rgb[1] + dst[1] * d_rgb[1],
                src[2] * s_rgb[2] + dst[2] * d_rgb[2],
                src[3] * s_a + dst[3] * d_a,
            ]
        } else {
            src
        };
        self.color[c_idx] = (out[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        self.color[c_idx + 1] = (out[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        self.color[c_idx + 2] = (out[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        self.color[c_idx + 3] = (out[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
}

#[inline]
fn blend_factor(factor: u32, src: [f32; 4], dst: [f32; 4]) -> [f32; 4] {
    match factor {
        GL_ZERO => [0.0; 4],
        GL_ONE => [1.0; 4],
        GL_SRC_COLOR => src,
        GL_ONE_MINUS_SRC_COLOR => [1.0 - src[0], 1.0 - src[1], 1.0 - src[2], 1.0 - src[3]],
        GL_DST_COLOR => dst,
        GL_ONE_MINUS_DST_COLOR => [1.0 - dst[0], 1.0 - dst[1], 1.0 - dst[2], 1.0 - dst[3]],
        GL_SRC_ALPHA => [src[3]; 4],
        GL_ONE_MINUS_SRC_ALPHA => [1.0 - src[3]; 4],
        GL_DST_ALPHA => [dst[3]; 4],
        GL_ONE_MINUS_DST_ALPHA => [1.0 - dst[3]; 4],
        _ => [1.0; 4],
    }
}

#[inline]
fn edge_fn(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}

#[inline]
fn edge_is_top_left(ax: f32, ay: f32, bx: f32, by: f32) -> bool {
    by < ay || (by == ay && bx > ax)
}

#[inline]
fn tri_covers(w0: f32, w1: f32, w2: f32, tl0: bool, tl1: bool, tl2: bool) -> bool {
    (w0 > 0.0 || (w0 == 0.0 && tl0))
        && (w1 > 0.0 || (w1 == 0.0 && tl1))
        && (w2 > 0.0 || (w2 == 0.0 && tl2))
}

#[inline]
fn compare_passes(incoming: f32, reference: f32, func: u32) -> bool {
    match func {
        GL_NEVER => false,
        GL_LESS => incoming < reference,
        GL_EQUAL => incoming == reference,
        GL_LEQUAL => incoming <= reference,
        GL_GREATER => incoming > reference,
        GL_NOTEQUAL => incoming != reference,
        GL_GEQUAL => incoming >= reference,
        GL_ALWAYS => true,
        _ => incoming < reference,
    }
}

fn lerp_vertex(a: &ShadedVertex, b: &ShadedVertex, t: f32) -> ShadedVertex {
    let clip_pos = [
        a.clip_pos[0] + (b.clip_pos[0] - a.clip_pos[0]) * t,
        a.clip_pos[1] + (b.clip_pos[1] - a.clip_pos[1]) * t,
        a.clip_pos[2] + (b.clip_pos[2] - a.clip_pos[2]) * t,
        a.clip_pos[3] + (b.clip_pos[3] - a.clip_pos[3]) * t,
    ];
    let varyings = a
        .varyings
        .iter()
        .zip(b.varyings.iter())
        .map(|((name, va, dims), (_, vb, _))| {
            let v = [
                va[0] + (vb[0] - va[0]) * t,
                va[1] + (vb[1] - va[1]) * t,
                va[2] + (vb[2] - va[2]) * t,
                va[3] + (vb[3] - va[3]) * t,
            ];
            (name.clone(), v, *dims)
        })
        .collect();
    ShadedVertex { clip_pos, varyings }
}

fn clip_polygon_plane(
    poly: &[ShadedVertex],
    dist_fn: impl Fn(&ShadedVertex) -> f32,
) -> Vec<ShadedVertex> {
    if poly.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(poly.len() + 1);
    let mut prev = &poly[poly.len() - 1];
    let mut d_prev = dist_fn(prev);
    let mut in_prev = d_prev >= 0.0;
    for curr in poly {
        let d_curr = dist_fn(curr);
        let in_curr = d_curr >= 0.0;
        if in_curr {
            if !in_prev {
                let denom = d_prev - d_curr;
                let t = if denom.abs() > 1e-12 {
                    (d_prev / denom).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                out.push(lerp_vertex(prev, curr, t));
            }
            out.push(curr.clone());
        } else if in_prev {
            let denom = d_prev - d_curr;
            let t = if denom.abs() > 1e-12 {
                (d_prev / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            out.push(lerp_vertex(prev, curr, t));
        }
        prev = curr;
        d_prev = d_curr;
        in_prev = in_curr;
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rasterize_triangle(
    fb: &mut Framebuffer,
    v0: &ShadedVertex,
    v1: &ShadedVertex,
    v2: &ShadedVertex,
    state: &RasterState,
    frag_ast: &ShaderAst,
    fast_frag: Option<&FastFragProgram>,
    uniforms: &HashMap<String, GlslVal>,
    textures: &[Option<&Texture2D>],
) {
    if fb.width == 0 || fb.height == 0 {
        return;
    }
    let near0 = v0.clip_pos[2] + v0.clip_pos[3];
    let near1 = v1.clip_pos[2] + v1.clip_pos[3];
    let near2 = v2.clip_pos[2] + v2.clip_pos[3];
    if near0 < 0.0 && near1 < 0.0 && near2 < 0.0 {
        return;
    }
    let far0 = v0.clip_pos[3] - v0.clip_pos[2];
    let far1 = v1.clip_pos[3] - v1.clip_pos[2];
    let far2 = v2.clip_pos[3] - v2.clip_pos[2];
    if far0 < 0.0 && far1 < 0.0 && far2 < 0.0 {
        return;
    }
    if near0 >= 0.0 && near1 >= 0.0 && near2 >= 0.0 && far0 >= 0.0 && far1 >= 0.0 && far2 >= 0.0 {
        rasterize_clipped_triangle(
            fb, v0, v1, v2, state, frag_ast, fast_frag, uniforms, textures,
        );
        return;
    }
    let poly = vec![v0.clone(), v1.clone(), v2.clone()];
    let poly = clip_polygon_plane(&poly, |v| v.clip_pos[2] + v.clip_pos[3]);
    if poly.len() < 3 {
        return;
    }
    let poly = clip_polygon_plane(&poly, |v| v.clip_pos[3] - v.clip_pos[2]);
    if poly.len() < 3 {
        return;
    }
    for idx in 1..(poly.len() - 1) {
        rasterize_clipped_triangle(
            fb,
            &poly[0],
            &poly[idx],
            &poly[idx + 1],
            state,
            frag_ast,
            fast_frag,
            uniforms,
            textures,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn rasterize_clipped_triangle(
    fb: &mut Framebuffer,
    v0: &ShadedVertex,
    v1: &ShadedVertex,
    v2: &ShadedVertex,
    state: &RasterState,
    frag_ast: &ShaderAst,
    fast_frag: Option<&FastFragProgram>,
    uniforms: &HashMap<String, GlslVal>,
    textures: &[Option<&Texture2D>],
) {
    if v0.clip_pos[3] <= 1e-6 || v1.clip_pos[3] <= 1e-6 || v2.clip_pos[3] <= 1e-6 {
        return;
    }
    let inv_w0 = 1.0 / v0.clip_pos[3];
    let inv_w1 = 1.0 / v1.clip_pos[3];
    let inv_w2 = 1.0 / v2.clip_pos[3];

    let vp_x = state.viewport[0] as f32;
    let vp_y = state.viewport[1] as f32;
    let vp_w = state.viewport[2] as f32;
    let vp_h = state.viewport[3] as f32;
    let depth_scale = state.depth_far - state.depth_near;

    let sx0 = vp_x + (v0.clip_pos[0] * inv_w0 * 0.5 + 0.5) * vp_w;
    let sy0 = vp_y + (v0.clip_pos[1] * inv_w0 * 0.5 + 0.5) * vp_h;
    let sz0 = state.depth_near + (v0.clip_pos[2] * inv_w0 * 0.5 + 0.5) * depth_scale;

    let sx1 = vp_x + (v1.clip_pos[0] * inv_w1 * 0.5 + 0.5) * vp_w;
    let sy1 = vp_y + (v1.clip_pos[1] * inv_w1 * 0.5 + 0.5) * vp_h;
    let sz1 = state.depth_near + (v1.clip_pos[2] * inv_w1 * 0.5 + 0.5) * depth_scale;

    let sx2 = vp_x + (v2.clip_pos[0] * inv_w2 * 0.5 + 0.5) * vp_w;
    let sy2 = vp_y + (v2.clip_pos[1] * inv_w2 * 0.5 + 0.5) * vp_h;
    let sz2 = state.depth_near + (v2.clip_pos[2] * inv_w2 * 0.5 + 0.5) * depth_scale;

    let area = edge_fn(sx0, sy0, sx1, sy1, sx2, sy2);
    if area.abs() < 1e-6 {
        return;
    }
    if state.cull_enabled {
        let is_front = if state.front_face_ccw {
            area < 0.0
        } else {
            area > 0.0
        };
        let culled = match state.cull_mode {
            GL_FRONT => is_front,
            GL_BACK => !is_front,
            GL_FRONT_AND_BACK => true,
            _ => !is_front,
        };
        if culled {
            return;
        }
    }
    let (v0, v1, v2, sx0, sy0, sz0, inv_w0, sx1, sy1, sz1, inv_w1, sx2, sy2, sz2, inv_w2, area) =
        if area < 0.0 {
            (
                v0, v2, v1, sx0, sy0, sz0, inv_w0, sx2, sy2, sz2, inv_w2, sx1, sy1, sz1, inv_w1,
                -area,
            )
        } else {
            (
                v0, v1, v2, sx0, sy0, sz0, inv_w0, sx1, sy1, sz1, inv_w1, sx2, sy2, sz2, inv_w2,
                area,
            )
        };
    let tl0 = edge_is_top_left(sx1, sy1, sx2, sy2);
    let tl1 = edge_is_top_left(sx2, sy2, sx0, sy0);
    let tl2 = edge_is_top_left(sx0, sy0, sx1, sy1);

    let (x_lo, y_lo, x_hi, y_hi) = {
        let mut min_x = sx0.min(sx1).min(sx2).floor() as i32;
        let mut max_x = sx0.max(sx1).max(sx2).ceil() as i32;
        let mut min_y = sy0.min(sy1).min(sy2).floor() as i32;
        let mut max_y = sy0.max(sy1).max(sy2).ceil() as i32;

        min_x = min_x.max(state.viewport[0]).max(0);
        min_y = min_y.max(state.viewport[1]).max(0);
        max_x = max_x
            .min(state.viewport[0] + state.viewport[2] - 1)
            .min(fb.width as i32 - 1);
        max_y = max_y
            .min(state.viewport[1] + state.viewport[3] - 1)
            .min(fb.height as i32 - 1);

        if state.scissor_enabled {
            min_x = min_x.max(state.scissor[0]);
            min_y = min_y.max(state.scissor[1]);
            max_x = max_x.min(state.scissor[0] + state.scissor[2] - 1);
            max_y = max_y.min(state.scissor[1] + state.scissor[3] - 1);
        }
        (min_x, min_y, max_x, max_y)
    };
    if x_lo > x_hi || y_lo > y_hi {
        return;
    }

    let inv_area = 1.0 / area;
    let find_var = |name: &str| v0.varyings.iter().position(|(n, _, _)| n == name);

    if let Some(fast) = fast_frag {
        match fast {
            FastFragProgram::ColorTimesTexture {
                color_varying,
                uv_varying,
                sampler_uniform,
            } => {
                if let (Some(c_idx), Some(uv_idx)) = (find_var(color_varying), find_var(uv_varying))
                {
                    let unit = uniforms
                        .get(sampler_uniform)
                        .copied()
                        .map(GlslVal::as_i32)
                        .unwrap_or(0)
                        .max(0) as usize;
                    let tex = textures.get(unit).and_then(|t| *t);
                    let c0 = v0.varyings[c_idx].1;
                    let c1 = v1.varyings[c_idx].1;
                    let c2 = v2.varyings[c_idx].1;
                    let u0 = v0.varyings[uv_idx].1;
                    let u1 = v1.varyings[uv_idx].1;
                    let u2 = v2.varyings[uv_idx].1;
                    for py in y_lo..=y_hi {
                        let fy = (py as f32) + 0.5;
                        for px in x_lo..=x_hi {
                            let fx = (px as f32) + 0.5;
                            let w0 = edge_fn(sx1, sy1, sx2, sy2, fx, fy) * inv_area;
                            let w1 = edge_fn(sx2, sy2, sx0, sy0, fx, fy) * inv_area;
                            let w2 = 1.0 - w0 - w1;
                            if !tri_covers(w0, w1, w2, tl0, tl1, tl2) {
                                continue;
                            }
                            let pw0 = w0 * inv_w0;
                            let pw1 = w1 * inv_w1;
                            let pw2 = w2 * inv_w2;
                            let inv_sum = 1.0 / (pw0 + pw1 + pw2);
                            let b0 = pw0 * inv_sum;
                            let b1 = pw1 * inv_sum;
                            let b2 = pw2 * inv_sum;
                            let u = u0[0] * b0 + u1[0] * b1 + u2[0] * b2;
                            let v = u0[1] * b0 + u1[1] * b1 + u2[1] * b2;
                            let t = tex.map(|t| t.sample(u, v)).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                            let col = [
                                (c0[0] * b0 + c1[0] * b1 + c2[0] * b2) * t[0],
                                (c0[1] * b0 + c1[1] * b1 + c2[1] * b2) * t[1],
                                (c0[2] * b0 + c1[2] * b1 + c2[2] * b2) * t[2],
                                (c0[3] * b0 + c1[3] * b1 + c2[3] * b2) * t[3],
                            ];
                            let z = sz0 * w0 + sz1 * w1 + sz2 * w2;
                            fb.write_pixel(px as u32, py as u32, z, col, state);
                        }
                    }
                    return;
                }
            }
            FastFragProgram::TextureOnly {
                uv_varying,
                sampler_uniform,
            } => {
                if let Some(uv_idx) = find_var(uv_varying) {
                    let unit = uniforms
                        .get(sampler_uniform)
                        .copied()
                        .map(GlslVal::as_i32)
                        .unwrap_or(0)
                        .max(0) as usize;
                    let tex = textures.get(unit).and_then(|t| *t);
                    let u0 = v0.varyings[uv_idx].1;
                    let u1 = v1.varyings[uv_idx].1;
                    let u2 = v2.varyings[uv_idx].1;
                    for py in y_lo..=y_hi {
                        let fy = (py as f32) + 0.5;
                        for px in x_lo..=x_hi {
                            let fx = (px as f32) + 0.5;
                            let w0 = edge_fn(sx1, sy1, sx2, sy2, fx, fy) * inv_area;
                            let w1 = edge_fn(sx2, sy2, sx0, sy0, fx, fy) * inv_area;
                            let w2 = 1.0 - w0 - w1;
                            if !tri_covers(w0, w1, w2, tl0, tl1, tl2) {
                                continue;
                            }
                            let pw0 = w0 * inv_w0;
                            let pw1 = w1 * inv_w1;
                            let pw2 = w2 * inv_w2;
                            let inv_sum = 1.0 / (pw0 + pw1 + pw2);
                            let u = (u0[0] * pw0 + u1[0] * pw1 + u2[0] * pw2) * inv_sum;
                            let v = (u0[1] * pw0 + u1[1] * pw1 + u2[1] * pw2) * inv_sum;
                            let col = tex.map(|t| t.sample(u, v)).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                            let z = sz0 * w0 + sz1 * w1 + sz2 * w2;
                            fb.write_pixel(px as u32, py as u32, z, col, state);
                        }
                    }
                    return;
                }
            }
            FastFragProgram::ColorOnly { color_varying } => {
                if let Some(c_idx) = find_var(color_varying) {
                    let c0 = v0.varyings[c_idx].1;
                    let c1 = v1.varyings[c_idx].1;
                    let c2 = v2.varyings[c_idx].1;
                    for py in y_lo..=y_hi {
                        let fy = (py as f32) + 0.5;
                        for px in x_lo..=x_hi {
                            let fx = (px as f32) + 0.5;
                            let w0 = edge_fn(sx1, sy1, sx2, sy2, fx, fy) * inv_area;
                            let w1 = edge_fn(sx2, sy2, sx0, sy0, fx, fy) * inv_area;
                            let w2 = 1.0 - w0 - w1;
                            if !tri_covers(w0, w1, w2, tl0, tl1, tl2) {
                                continue;
                            }
                            let pw0 = w0 * inv_w0;
                            let pw1 = w1 * inv_w1;
                            let pw2 = w2 * inv_w2;
                            let inv_sum = 1.0 / (pw0 + pw1 + pw2);
                            let b0 = pw0 * inv_sum;
                            let b1 = pw1 * inv_sum;
                            let b2 = pw2 * inv_sum;
                            let col = [
                                c0[0] * b0 + c1[0] * b1 + c2[0] * b2,
                                c0[1] * b0 + c1[1] * b1 + c2[1] * b2,
                                c0[2] * b0 + c1[2] * b1 + c2[2] * b2,
                                c0[3] * b0 + c1[3] * b1 + c2[3] * b2,
                            ];
                            let z = sz0 * w0 + sz1 * w1 + sz2 * w2;
                            fb.write_pixel(px as u32, py as u32, z, col, state);
                        }
                    }
                    return;
                }
            }
            FastFragProgram::UniformColor { color_uniform } => {
                let col = uniforms
                    .get(color_uniform)
                    .copied()
                    .map(GlslVal::as_vec4)
                    .unwrap_or([1.0; 4]);
                for py in y_lo..=y_hi {
                    let fy = (py as f32) + 0.5;
                    for px in x_lo..=x_hi {
                        let fx = (px as f32) + 0.5;
                        let w0 = edge_fn(sx1, sy1, sx2, sy2, fx, fy) * inv_area;
                        let w1 = edge_fn(sx2, sy2, sx0, sy0, fx, fy) * inv_area;
                        let w2 = 1.0 - w0 - w1;
                        if !tri_covers(w0, w1, w2, tl0, tl1, tl2) {
                            continue;
                        }
                        let z = sz0 * w0 + sz1 * w1 + sz2 * w2;
                        fb.write_pixel(px as u32, py as u32, z, col, state);
                    }
                }
                return;
            }
        }
    }

    let mut env = EvalEnv {
        vars: uniforms.clone(),
        textures,
        functions: &frag_ast.functions,
        discarded: false,
    };
    for py in y_lo..=y_hi {
        let fy = (py as f32) + 0.5;
        for px in x_lo..=x_hi {
            let fx = (px as f32) + 0.5;
            let w0 = edge_fn(sx1, sy1, sx2, sy2, fx, fy) * inv_area;
            let w1 = edge_fn(sx2, sy2, sx0, sy0, fx, fy) * inv_area;
            let w2 = 1.0 - w0 - w1;
            if !tri_covers(w0, w1, w2, tl0, tl1, tl2) {
                continue;
            }
            let pw0 = w0 * inv_w0;
            let pw1 = w1 * inv_w1;
            let pw2 = w2 * inv_w2;
            let inv_sum = 1.0 / (pw0 + pw1 + pw2);
            let b0 = pw0 * inv_sum;
            let b1 = pw1 * inv_sum;
            let b2 = pw2 * inv_sum;
            for (idx, (name, val0, dims)) in v0.varyings.iter().enumerate() {
                let val1 = v1.varyings[idx].1;
                let val2 = v2.varyings[idx].1;
                let interp = [
                    val0[0] * b0 + val1[0] * b1 + val2[0] * b2,
                    val0[1] * b0 + val1[1] * b1 + val2[1] * b2,
                    val0[2] * b0 + val1[2] * b1 + val2[2] * b2,
                    val0[3] * b0 + val1[3] * b1 + val2[3] * b2,
                ];
                let gv = match dims {
                    1 => GlslVal::Float(interp[0]),
                    2 => GlslVal::Vec2([interp[0], interp[1]]),
                    3 => GlslVal::Vec3([interp[0], interp[1], interp[2]]),
                    _ => GlslVal::Vec4(interp),
                };
                env.vars.insert(name.clone(), gv);
            }
            env.vars.insert(
                "gl_FragCoord".to_owned(),
                GlslVal::Vec4([fx, fy, sz0 * w0 + sz1 * w1 + sz2 * w2, inv_sum]),
            );
            env.discarded = false;
            env.exec_main();
            if env.discarded {
                continue;
            }
            let col = env
                .vars
                .get("gl_FragColor")
                .copied()
                .map(GlslVal::as_vec4)
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let z = sz0 * w0 + sz1 * w1 + sz2 * w2;
            fb.write_pixel(px as u32, py as u32, z, col, state);
        }
    }
}
