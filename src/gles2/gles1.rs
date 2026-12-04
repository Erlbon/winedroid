use super::context::{
    Gles2Context, VertexAttribSource, VertexAttribState, GL_FRAGMENT_SHADER, GL_VERTEX_SHADER,
};
use super::glsl::GlslVal;

pub(crate) const GL_MODELVIEW: u32 = 0x1700;
pub(crate) const GL_PROJECTION: u32 = 0x1701;
pub(crate) const GL_TEXTURE: u32 = 0x1702;

pub(crate) const GL_VERTEX_ARRAY: u32 = 0x8074;
pub(crate) const GL_NORMAL_ARRAY: u32 = 0x8075;
pub(crate) const GL_COLOR_ARRAY: u32 = 0x8076;
pub(crate) const GL_TEXTURE_COORD_ARRAY: u32 = 0x8078;

pub(crate) const GL_TEXTURE_ENV: u32 = 0x2300;
pub(crate) const GL_TEXTURE_ENV_MODE: u32 = 0x2200;
pub(crate) const GL_MODULATE: u32 = 0x2100;
pub(crate) const GL_REPLACE: u32 = 0x1E01;

const MAX_MATRIX_STACK_DEPTH: usize = 64;

pub(crate) const MAT4_IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

#[derive(Debug, Clone, Copy, Default)]
struct Gles1Programs {
    solid: u32,
    vertex_color: u32,
    tex_uniform_color: u32,
    tex_vertex_color: u32,
    tex_replace: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Gles1State {
    pub(crate) matrix_mode: u32,
    pub(crate) modelview_stack: Vec<[f32; 16]>,
    pub(crate) projection_stack: Vec<[f32; 16]>,
    pub(crate) texture_stack: Vec<[f32; 16]>,
    pub(crate) current_color: [f32; 4],
    pub(crate) tex_env_mode: u32,
    pub(crate) texture_2d_enabled: bool,
    pub(crate) vertex_array_enabled: bool,
    pub(crate) color_array_enabled: bool,
    pub(crate) tex_coord_array_enabled: bool,
    pub(crate) normal_array_enabled: bool,
    pub(crate) vertex_pointer: VertexAttribState,
    pub(crate) color_pointer: VertexAttribState,
    pub(crate) tex_coord_pointer: VertexAttribState,
    pub(crate) normal_pointer: VertexAttribState,
    programs: Option<Gles1Programs>,
}

impl Default for Gles1State {
    fn default() -> Self {
        Self {
            matrix_mode: GL_MODELVIEW,
            modelview_stack: vec![MAT4_IDENTITY],
            projection_stack: vec![MAT4_IDENTITY],
            texture_stack: vec![MAT4_IDENTITY],
            current_color: [1.0, 1.0, 1.0, 1.0],
            tex_env_mode: GL_MODULATE,
            texture_2d_enabled: false,
            vertex_array_enabled: false,
            color_array_enabled: false,
            tex_coord_array_enabled: false,
            normal_array_enabled: false,
            vertex_pointer: VertexAttribState::default(),
            color_pointer: VertexAttribState::default(),
            tex_coord_pointer: VertexAttribState::default(),
            normal_pointer: VertexAttribState::default(),
            programs: None,
        }
    }
}

impl Gles1State {
    fn active_stack_mut(&mut self) -> &mut Vec<[f32; 16]> {
        match self.matrix_mode {
            GL_PROJECTION => &mut self.projection_stack,
            GL_TEXTURE => &mut self.texture_stack,
            _ => &mut self.modelview_stack,
        }
    }

    #[cfg(test)]
    pub(crate) fn current_matrix(&self) -> [f32; 16] {
        let stack = match self.matrix_mode {
            GL_PROJECTION => &self.projection_stack,
            GL_TEXTURE => &self.texture_stack,
            _ => &self.modelview_stack,
        };
        stack.last().copied().unwrap_or(MAT4_IDENTITY)
    }

    pub(crate) fn modelview_matrix(&self) -> [f32; 16] {
        self.modelview_stack
            .last()
            .copied()
            .unwrap_or(MAT4_IDENTITY)
    }

    pub(crate) fn projection_matrix(&self) -> [f32; 16] {
        self.projection_stack
            .last()
            .copied()
            .unwrap_or(MAT4_IDENTITY)
    }

    pub(crate) fn texture_matrix(&self) -> [f32; 16] {
        self.texture_stack.last().copied().unwrap_or(MAT4_IDENTITY)
    }

    pub(crate) fn tex_env(&mut self, target: u32, pname: u32, param: u32) {
        if target == GL_TEXTURE_ENV
            && pname == GL_TEXTURE_ENV_MODE
            && matches!(param, GL_MODULATE | GL_REPLACE)
        {
            self.tex_env_mode = param;
        }
    }

    pub(crate) fn matrix_mode(&mut self, mode: u32) {
        if matches!(mode, GL_MODELVIEW | GL_PROJECTION | GL_TEXTURE) {
            self.matrix_mode = mode;
        }
    }

    pub(crate) fn load_identity(&mut self) {
        if let Some(top) = self.active_stack_mut().last_mut() {
            *top = MAT4_IDENTITY;
        }
    }

    pub(crate) fn push_matrix(&mut self) {
        let stack = self.active_stack_mut();
        if stack.len() < MAX_MATRIX_STACK_DEPTH {
            let top = stack.last().copied().unwrap_or(MAT4_IDENTITY);
            stack.push(top);
        }
    }

    pub(crate) fn pop_matrix(&mut self) {
        let stack = self.active_stack_mut();
        if stack.len() > 1 {
            stack.pop();
        }
    }

    pub(crate) fn load_matrixf(&mut self, m: [f32; 16]) {
        if let Some(top) = self.active_stack_mut().last_mut() {
            *top = m;
        }
    }

    pub(crate) fn mult_matrixf(&mut self, rhs: [f32; 16]) {
        if let Some(top) = self.active_stack_mut().last_mut() {
            *top = mat4_mul(*top, rhs);
        }
    }

    pub(crate) fn translatef(&mut self, x: f32, y: f32, z: f32) {
        let m = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
        ];
        self.mult_matrixf(m);
    }

    pub(crate) fn scalef(&mut self, x: f32, y: f32, z: f32) {
        let m = [
            x, 0.0, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, 0.0, z, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        self.mult_matrixf(m);
    }

    pub(crate) fn rotatef(&mut self, angle_deg: f32, x: f32, y: f32, z: f32) {
        let len = (x * x + y * y + z * z).sqrt();
        if len < 1e-12 {
            return;
        }
        let (ux, uy, uz) = (x / len, y / len, z / len);
        let rad = angle_deg.to_radians();
        let (s, c) = rad.sin_cos();
        let nc = 1.0 - c;
        let m = [
            ux * ux * nc + c,
            uy * ux * nc + uz * s,
            uz * ux * nc - uy * s,
            0.0,
            ux * uy * nc - uz * s,
            uy * uy * nc + c,
            uz * uy * nc + ux * s,
            0.0,
            ux * uz * nc + uy * s,
            uy * uz * nc - ux * s,
            uz * uz * nc + c,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
        ];
        self.mult_matrixf(m);
    }

    pub(crate) fn orthof(
        &mut self,
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        z_near: f32,
        z_far: f32,
    ) {
        let rl = right - left;
        let tb = top - bottom;
        let fn_ = z_far - z_near;
        if rl.abs() < 1e-12 || tb.abs() < 1e-12 || fn_.abs() < 1e-12 {
            return;
        }
        let m = [
            2.0 / rl,
            0.0,
            0.0,
            0.0,
            0.0,
            2.0 / tb,
            0.0,
            0.0,
            0.0,
            0.0,
            -2.0 / fn_,
            0.0,
            -(right + left) / rl,
            -(top + bottom) / tb,
            -(z_far + z_near) / fn_,
            1.0,
        ];
        self.mult_matrixf(m);
    }

    pub(crate) fn frustumf(
        &mut self,
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        z_near: f32,
        z_far: f32,
    ) {
        let rl = right - left;
        let tb = top - bottom;
        let fn_ = z_far - z_near;
        if rl.abs() < 1e-12 || tb.abs() < 1e-12 || fn_.abs() < 1e-12 || z_near <= 0.0 {
            return;
        }
        let m = [
            (2.0 * z_near) / rl,
            0.0,
            0.0,
            0.0,
            0.0,
            (2.0 * z_near) / tb,
            0.0,
            0.0,
            (right + left) / rl,
            (top + bottom) / tb,
            -(z_far + z_near) / fn_,
            -1.0,
            0.0,
            0.0,
            (-2.0 * z_far * z_near) / fn_,
            0.0,
        ];
        self.mult_matrixf(m);
    }

    pub(crate) fn perspective(&mut self, fovy_deg: f32, aspect: f32, z_near: f32, z_far: f32) {
        if aspect.abs() < 1e-12 || (z_far - z_near).abs() < 1e-12 || z_near <= 0.0 {
            return;
        }
        let top = z_near * (fovy_deg.to_radians() * 0.5).tan();
        let bottom = -top;
        let left = bottom * aspect;
        let right = top * aspect;
        self.frustumf(left, right, bottom, top, z_near, z_far);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn look_at(
        &mut self,
        eye_x: f32,
        eye_y: f32,
        eye_z: f32,
        center_x: f32,
        center_y: f32,
        center_z: f32,
        up_x: f32,
        up_y: f32,
        up_z: f32,
    ) {
        let mut fx = center_x - eye_x;
        let mut fy = center_y - eye_y;
        let mut fz = center_z - eye_z;
        let f_len = (fx * fx + fy * fy + fz * fz).sqrt();
        if f_len < 1e-12 {
            return;
        }
        fx /= f_len;
        fy /= f_len;
        fz /= f_len;

        let mut sx = fy * up_z - fz * up_y;
        let mut sy = fz * up_x - fx * up_z;
        let mut sz = fx * up_y - fy * up_x;
        let s_len = (sx * sx + sy * sy + sz * sz).sqrt();
        if s_len < 1e-12 {
            return;
        }
        sx /= s_len;
        sy /= s_len;
        sz /= s_len;

        let ux = sy * fz - sz * fy;
        let uy = sz * fx - sx * fz;
        let uz = sx * fy - sy * fx;

        let m = [
            sx, ux, -fx, 0.0, sy, uy, -fy, 0.0, sz, uz, -fz, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        self.mult_matrixf(m);
        self.translatef(-eye_x, -eye_y, -eye_z);
    }

    pub(crate) fn set_client_state(&mut self, array: u32, enabled: bool) {
        match array {
            GL_VERTEX_ARRAY => self.vertex_array_enabled = enabled,
            GL_COLOR_ARRAY => self.color_array_enabled = enabled,
            GL_TEXTURE_COORD_ARRAY => self.tex_coord_array_enabled = enabled,
            GL_NORMAL_ARRAY => self.normal_array_enabled = enabled,
            _ => {}
        }
    }
}

pub(crate) fn mat4_mul(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            out[col * 4 + row] = a[row] * b[col * 4]
                + a[4 + row] * b[col * 4 + 1]
                + a[8 + row] * b[col * 4 + 2]
                + a[12 + row] * b[col * 4 + 3];
        }
    }
    out
}

pub(crate) fn mat4_mul_vec4(m: [f32; 16], v: [f32; 4]) -> [f32; 4] {
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12] * v[3],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13] * v[3],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14] * v[3],
        m[3] * v[0] + m[7] * v[1] + m[11] * v[2] + m[15] * v[3],
    ]
}

pub(crate) fn mat4_invert(m: [f32; 16]) -> Option<[f32; 16]> {
    let mut inv = [0.0f32; 16];
    inv[0] = m[5] * m[10] * m[15] - m[5] * m[11] * m[14] - m[9] * m[6] * m[15]
        + m[9] * m[7] * m[14]
        + m[13] * m[6] * m[11]
        - m[13] * m[7] * m[10];
    inv[4] = -m[4] * m[10] * m[15] + m[4] * m[11] * m[14] + m[8] * m[6] * m[15]
        - m[8] * m[7] * m[14]
        - m[12] * m[6] * m[11]
        + m[12] * m[7] * m[10];
    inv[8] = m[4] * m[9] * m[15] - m[4] * m[11] * m[13] - m[8] * m[5] * m[15]
        + m[8] * m[7] * m[13]
        + m[12] * m[5] * m[11]
        - m[12] * m[7] * m[9];
    inv[12] = -m[4] * m[9] * m[14] + m[4] * m[10] * m[13] + m[8] * m[5] * m[14]
        - m[8] * m[6] * m[13]
        - m[12] * m[5] * m[10]
        + m[12] * m[6] * m[9];
    inv[1] = -m[1] * m[10] * m[15] + m[1] * m[11] * m[14] + m[9] * m[2] * m[15]
        - m[9] * m[3] * m[14]
        - m[13] * m[2] * m[11]
        + m[13] * m[3] * m[10];
    inv[5] = m[0] * m[10] * m[15] - m[0] * m[11] * m[14] - m[8] * m[2] * m[15]
        + m[8] * m[3] * m[14]
        + m[12] * m[2] * m[11]
        - m[12] * m[3] * m[10];
    inv[9] = -m[0] * m[9] * m[15] + m[0] * m[11] * m[13] + m[8] * m[1] * m[15]
        - m[8] * m[3] * m[13]
        - m[12] * m[1] * m[11]
        + m[12] * m[3] * m[9];
    inv[13] = m[0] * m[9] * m[14] - m[0] * m[10] * m[13] - m[8] * m[1] * m[14]
        + m[8] * m[2] * m[13]
        + m[12] * m[1] * m[10]
        - m[12] * m[2] * m[9];
    inv[2] = m[1] * m[6] * m[15] - m[1] * m[7] * m[14] - m[5] * m[2] * m[15]
        + m[5] * m[3] * m[14]
        + m[13] * m[2] * m[7]
        - m[13] * m[3] * m[6];
    inv[6] = -m[0] * m[6] * m[15] + m[0] * m[7] * m[14] + m[4] * m[2] * m[15]
        - m[4] * m[3] * m[14]
        - m[12] * m[2] * m[7]
        + m[12] * m[3] * m[6];
    inv[10] = m[0] * m[5] * m[15] - m[0] * m[7] * m[13] - m[4] * m[1] * m[15]
        + m[4] * m[3] * m[13]
        + m[12] * m[1] * m[7]
        - m[12] * m[3] * m[5];
    inv[14] = -m[0] * m[5] * m[14] + m[0] * m[6] * m[13] + m[4] * m[1] * m[14]
        - m[4] * m[2] * m[13]
        - m[12] * m[1] * m[6]
        + m[12] * m[2] * m[5];
    inv[3] = -m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11]
        - m[5] * m[3] * m[10]
        - m[9] * m[2] * m[7]
        + m[9] * m[3] * m[6];
    inv[7] = m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11]
        + m[4] * m[3] * m[10]
        + m[8] * m[2] * m[7]
        - m[8] * m[3] * m[6];
    inv[11] = -m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11]
        - m[4] * m[3] * m[9]
        - m[8] * m[1] * m[7]
        + m[8] * m[3] * m[5];
    inv[15] = m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10]
        + m[4] * m[2] * m[9]
        + m[8] * m[1] * m[6]
        - m[8] * m[2] * m[5];

    let det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12];
    if det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    for v in &mut inv {
        *v *= inv_det;
    }
    Some(inv)
}

impl Gles2Context {
    fn compile_internal_gles1_program(&mut self, vs_src: &str, fs_src: &str) -> u32 {
        let vs = self.create_shader(GL_VERTEX_SHADER);
        self.shader_source(vs, vs_src.to_owned());
        self.compile_shader(vs);
        let fs = self.create_shader(GL_FRAGMENT_SHADER);
        self.shader_source(fs, fs_src.to_owned());
        self.compile_shader(fs);
        let prog = self.create_program();
        self.attach_shader(prog, vs);
        self.attach_shader(prog, fs);
        self.bind_attrib_location(prog, 0, "a_pos".to_owned());
        self.bind_attrib_location(prog, 1, "a_color".to_owned());
        self.bind_attrib_location(prog, 2, "a_uv".to_owned());
        self.link_program(prog);
        prog
    }

    fn ensure_gles1_programs(&mut self) -> Gles1Programs {
        if let Some(progs) = self.gles1.programs {
            return progs;
        }
        let solid = self.compile_internal_gles1_program(
            "uniform mat4 u_mvp;\nattribute vec4 a_pos;\nvoid main() {\n  gl_Position = u_mvp * a_pos;\n}",
            "precision mediump float;\nuniform vec4 u_color;\nvoid main() {\n  gl_FragColor = u_color;\n}",
        );
        let vertex_color = self.compile_internal_gles1_program(
            "uniform mat4 u_mvp;\nattribute vec4 a_pos;\nattribute vec4 a_color;\nvarying vec4 v_color;\nvoid main() {\n  v_color = a_color;\n  gl_Position = u_mvp * a_pos;\n}",
            "precision mediump float;\nvarying vec4 v_color;\nvoid main() {\n  gl_FragColor = v_color;\n}",
        );
        let tex_uniform_color = self.compile_internal_gles1_program(
            "uniform mat4 u_mvp;\nuniform mat4 u_tex_matrix;\nuniform vec4 u_color;\nattribute vec4 a_pos;\nattribute vec2 a_uv;\nvarying vec4 v_color;\nvarying vec2 v_uv;\nvoid main() {\n  v_color = u_color;\n  vec4 tc = u_tex_matrix * vec4(a_uv.x, a_uv.y, 0.0, 1.0);\n  v_uv = tc.xy;\n  gl_Position = u_mvp * a_pos;\n}",
            "precision mediump float;\nuniform sampler2D u_tex;\nvarying vec4 v_color;\nvarying vec2 v_uv;\nvoid main() {\n  gl_FragColor = v_color * texture2D(u_tex, v_uv);\n}",
        );
        let tex_vertex_color = self.compile_internal_gles1_program(
            "uniform mat4 u_mvp;\nuniform mat4 u_tex_matrix;\nattribute vec4 a_pos;\nattribute vec4 a_color;\nattribute vec2 a_uv;\nvarying vec4 v_color;\nvarying vec2 v_uv;\nvoid main() {\n  v_color = a_color;\n  vec4 tc = u_tex_matrix * vec4(a_uv.x, a_uv.y, 0.0, 1.0);\n  v_uv = tc.xy;\n  gl_Position = u_mvp * a_pos;\n}",
            "precision mediump float;\nuniform sampler2D u_tex;\nvarying vec4 v_color;\nvarying vec2 v_uv;\nvoid main() {\n  gl_FragColor = v_color * texture2D(u_tex, v_uv);\n}",
        );
        let tex_replace = self.compile_internal_gles1_program(
            "uniform mat4 u_mvp;\nuniform mat4 u_tex_matrix;\nattribute vec4 a_pos;\nattribute vec2 a_uv;\nvarying vec2 v_uv;\nvoid main() {\n  vec4 tc = u_tex_matrix * vec4(a_uv.x, a_uv.y, 0.0, 1.0);\n  v_uv = tc.xy;\n  gl_Position = u_mvp * a_pos;\n}",
            "precision mediump float;\nuniform sampler2D u_tex;\nvarying vec2 v_uv;\nvoid main() {\n  gl_FragColor = texture2D(u_tex, v_uv);\n}",
        );
        let progs = Gles1Programs {
            solid,
            vertex_color,
            tex_uniform_color,
            tex_vertex_color,
            tex_replace,
        };
        self.gles1.programs = Some(progs);
        progs
    }

    pub(crate) fn gles1_set_pointer_buffer(
        &mut self,
        which: u32,
        size: usize,
        data_type: u32,
        stride: usize,
        data: Vec<u8>,
    ) {
        let normalized = which == GL_COLOR_ARRAY && data_type == super::context::GL_UNSIGNED_BYTE;
        let ptr = VertexAttribState {
            enabled: true,
            size,
            data_type,
            normalized,
            stride,
            source: VertexAttribSource::ClientBytes { data },
        };
        match which {
            GL_VERTEX_ARRAY => self.gles1.vertex_pointer = ptr,
            GL_COLOR_ARRAY => self.gles1.color_pointer = ptr,
            GL_TEXTURE_COORD_ARRAY => self.gles1.tex_coord_pointer = ptr,
            GL_NORMAL_ARRAY => self.gles1.normal_pointer = ptr,
            _ => {}
        }
    }

    pub(crate) fn gles1_set_pointer_vbo(
        &mut self,
        which: u32,
        size: usize,
        data_type: u32,
        stride: usize,
        offset: usize,
    ) {
        let normalized = which == GL_COLOR_ARRAY && data_type == super::context::GL_UNSIGNED_BYTE;
        let ptr = VertexAttribState {
            enabled: true,
            size,
            data_type,
            normalized,
            stride,
            source: VertexAttribSource::VboOffset {
                buffer_id: self.bound_array_buffer,
                offset,
            },
        };
        match which {
            GL_VERTEX_ARRAY => self.gles1.vertex_pointer = ptr,
            GL_COLOR_ARRAY => self.gles1.color_pointer = ptr,
            GL_TEXTURE_COORD_ARRAY => self.gles1.tex_coord_pointer = ptr,
            GL_NORMAL_ARRAY => self.gles1.normal_pointer = ptr,
            _ => {}
        }
    }

    fn prepare_gles1_draw(&mut self) -> Option<u32> {
        if !self.gles1.vertex_array_enabled {
            return None;
        }
        let progs = self.ensure_gles1_programs();
        let use_tex = self.gles1.texture_2d_enabled && self.gles1.tex_coord_array_enabled;
        let use_color = self.gles1.color_array_enabled;
        let prog = if use_tex && self.gles1.tex_env_mode == GL_REPLACE {
            progs.tex_replace
        } else {
            match (use_tex, use_color) {
                (false, false) => progs.solid,
                (false, true) => progs.vertex_color,
                (true, false) => progs.tex_uniform_color,
                (true, true) => progs.tex_vertex_color,
            }
        };

        let saved_program = self.active_program;
        self.use_program(prog);

        let mvp = mat4_mul(
            self.gles1.projection_matrix(),
            self.gles1.modelview_matrix(),
        );
        let u_mvp = self.get_uniform_location(prog, "u_mvp");
        if u_mvp >= 0 {
            self.set_uniform(u_mvp, GlslVal::Mat4(mvp));
        }
        let u_tex_matrix = self.get_uniform_location(prog, "u_tex_matrix");
        if u_tex_matrix >= 0 {
            self.set_uniform(u_tex_matrix, GlslVal::Mat4(self.gles1.texture_matrix()));
        }
        let u_color = self.get_uniform_location(prog, "u_color");
        if u_color >= 0 {
            self.set_uniform(u_color, GlslVal::Vec4(self.gles1.current_color));
        }
        let u_tex = self.get_uniform_location(prog, "u_tex");
        if u_tex >= 0 {
            self.set_uniform(u_tex, GlslVal::Int(0));
        }

        self.vertex_attribs[0] = self.gles1.vertex_pointer.clone();
        self.vertex_attribs[0].enabled = true;
        self.vertex_attribs[1] = self.gles1.color_pointer.clone();
        self.vertex_attribs[1].enabled = use_color;
        self.vertex_attribs[2] = self.gles1.tex_coord_pointer.clone();
        self.vertex_attribs[2].enabled = use_tex;

        Some(saved_program)
    }

    pub(crate) fn gles1_draw_arrays(&mut self, mode: u32, first: usize, count: usize) {
        let Some(saved) = self.prepare_gles1_draw() else {
            return;
        };
        self.draw_arrays(mode, first, count);
        self.active_program = saved;
    }

    pub(crate) fn gles1_draw_elements(
        &mut self,
        mode: u32,
        count: usize,
        index_type: u32,
        index_offset: usize,
        client_indices: Option<&[u8]>,
    ) {
        let Some(saved) = self.prepare_gles1_draw() else {
            return;
        };
        let elem_bytes = match index_type {
            super::context::GL_UNSIGNED_BYTE => 1usize,
            super::context::GL_UNSIGNED_SHORT => 2usize,
            _ => {
                self.active_program = saved;
                return;
            }
        };
        let need_bytes = count.saturating_mul(elem_bytes);
        if let Some(client) = client_indices {
            let end = need_bytes.min(client.len());
            self.draw_elements(mode, index_type, &client[..end]);
        } else if let Some(buf) = self.buffers.get(&self.bound_element_buffer).cloned() {
            if index_offset < buf.len() {
                let end = index_offset.saturating_add(need_bytes).min(buf.len());
                self.draw_elements(mode, index_type, &buf[index_offset..end]);
            }
        }
        self.active_program = saved;
    }
}
