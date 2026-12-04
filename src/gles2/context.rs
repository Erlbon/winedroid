use std::collections::HashMap;
use std::sync::Arc;

use super::gles1::Gles1State;
use super::glsl::{
    detect_fast_frag, parse_glsl, EvalEnv, FastFragProgram, GlslType, GlslVal, ShaderAst,
};
use super::raster::{
    rasterize_triangle, Framebuffer, RasterState, ShadedVertex, Texture2D, GL_ALWAYS, GL_BACK,
    GL_CCW, GL_CW, GL_FRONT, GL_FRONT_AND_BACK, GL_LESS, GL_ONE, GL_ZERO,
};

pub(crate) const GL_VERTEX_SHADER: u32 = 0x8B31;
pub(crate) const GL_FRAGMENT_SHADER: u32 = 0x8B30;
pub(crate) const GL_COMPILE_STATUS: u32 = 0x8B81;
pub(crate) const GL_LINK_STATUS: u32 = 0x8B82;
pub(crate) const GL_ACTIVE_UNIFORMS: u32 = 0x8B86;
pub(crate) const GL_ACTIVE_ATTRIBUTES: u32 = 0x8B89;

pub(crate) const GL_ARRAY_BUFFER: u32 = 0x8892;
pub(crate) const GL_ELEMENT_ARRAY_BUFFER: u32 = 0x8893;

pub(crate) const GL_TEXTURE_2D: u32 = 0x0DE1;
pub(crate) const GL_TEXTURE0: u32 = 0x84C0;
pub(crate) const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
pub(crate) const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
pub(crate) const GL_TEXTURE_WRAP_S: u32 = 0x2802;
pub(crate) const GL_TEXTURE_WRAP_T: u32 = 0x2803;

pub(crate) const GL_ALPHA: u32 = 0x1906;
pub(crate) const GL_RGB: u32 = 0x1907;
pub(crate) const GL_RGBA: u32 = 0x1908;
pub(crate) const GL_LUMINANCE: u32 = 0x1909;
pub(crate) const GL_LUMINANCE_ALPHA: u32 = 0x190A;

pub(crate) const GL_BYTE: u32 = 0x1400;
pub(crate) const GL_UNSIGNED_BYTE: u32 = 0x1401;
pub(crate) const GL_SHORT: u32 = 0x1402;
pub(crate) const GL_UNSIGNED_SHORT: u32 = 0x1403;
pub(crate) const GL_FLOAT: u32 = 0x1406;
pub(crate) const GL_FIXED: u32 = 0x140C;
pub(crate) const GL_UNSIGNED_SHORT_4_4_4_4: u32 = 0x8033;
pub(crate) const GL_UNSIGNED_SHORT_5_5_5_1: u32 = 0x8034;
pub(crate) const GL_UNSIGNED_SHORT_5_6_5: u32 = 0x8363;

pub(crate) const GL_POINTS: u32 = 0x0000;
pub(crate) const GL_LINES: u32 = 0x0001;
pub(crate) const GL_LINE_LOOP: u32 = 0x0002;
pub(crate) const GL_LINE_STRIP: u32 = 0x0003;
pub(crate) const GL_TRIANGLES: u32 = 0x0004;
pub(crate) const GL_TRIANGLE_STRIP: u32 = 0x0005;
pub(crate) const GL_TRIANGLE_FAN: u32 = 0x0006;

pub(crate) const GL_ALPHA_TEST: u32 = 0x0BC0;
pub(crate) const GL_BLEND: u32 = 0x0BE2;
pub(crate) const GL_CULL_FACE: u32 = 0x0B44;
pub(crate) const GL_DEPTH_TEST: u32 = 0x0B71;
pub(crate) const GL_SCISSOR_TEST: u32 = 0x0C11;

pub(crate) const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
pub(crate) const GL_DEPTH_BUFFER_BIT: u32 = 0x0100;

pub(crate) const MAX_VERTEX_ATTRIBS: usize = 16;
pub(crate) const MAX_TEXTURE_UNITS: usize = 32;

#[derive(Debug, Clone)]
pub(crate) struct ShaderObject {
    pub(crate) shader_type: u32,
    pub(crate) source: String,
    pub(crate) ast: Option<ShaderAst>,
    pub(crate) compile_status: bool,
    pub(crate) info_log: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ActiveSymbol {
    pub(crate) name: String,
    pub(crate) ty: GlslType,
    pub(crate) location: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct ProgramObject {
    pub(crate) vertex_shader: Option<u32>,
    pub(crate) fragment_shader: Option<u32>,
    pub(crate) bound_attribs: HashMap<String, u32>,
    pub(crate) vertex_ast: Option<ShaderAst>,
    pub(crate) fragment_ast: Option<ShaderAst>,
    pub(crate) fast_frag: Option<FastFragProgram>,
    pub(crate) active_uniforms: Vec<ActiveSymbol>,
    pub(crate) active_attribs: Vec<ActiveSymbol>,
    pub(crate) uniform_values: HashMap<u32, GlslVal>,
    pub(crate) link_status: bool,
    pub(crate) info_log: String,
}

impl ProgramObject {
    fn new() -> Self {
        Self {
            vertex_shader: None,
            fragment_shader: None,
            bound_attribs: HashMap::new(),
            vertex_ast: None,
            fragment_ast: None,
            fast_frag: None,
            active_uniforms: Vec::new(),
            active_attribs: Vec::new(),
            uniform_values: HashMap::new(),
            link_status: false,
            info_log: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum VertexAttribSource {
    None,
    VboOffset { buffer_id: u32, offset: usize },
    ClientBytes { data: Vec<u8> },
}

#[derive(Debug, Clone)]
pub(crate) struct VertexAttribState {
    pub(crate) enabled: bool,
    pub(crate) size: usize,
    pub(crate) data_type: u32,
    pub(crate) normalized: bool,
    pub(crate) stride: usize,
    pub(crate) source: VertexAttribSource,
}

impl Default for VertexAttribState {
    fn default() -> Self {
        Self {
            enabled: false,
            size: 4,
            data_type: GL_FLOAT,
            normalized: false,
            stride: 0,
            source: VertexAttribSource::None,
        }
    }
}

pub(crate) struct Gles2Context {
    pub(crate) framebuffer: Framebuffer,
    pub(crate) raster_state: RasterState,
    pub(crate) clear_color: [f32; 4],
    pub(crate) clear_depth: f32,
    pub(crate) next_id: u32,
    pub(crate) shaders: HashMap<u32, ShaderObject>,
    pub(crate) programs: HashMap<u32, ProgramObject>,
    pub(crate) buffers: HashMap<u32, Vec<u8>>,
    pub(crate) textures: HashMap<u32, Texture2D>,
    pub(crate) active_program: u32,
    pub(crate) bound_array_buffer: u32,
    pub(crate) bound_element_buffer: u32,
    pub(crate) active_texture_unit: usize,
    pub(crate) bound_textures: [u32; MAX_TEXTURE_UNITS],
    pub(crate) vertex_attribs: [VertexAttribState; MAX_VERTEX_ATTRIBS],
    pub(crate) unpack_alignment: u32,
    pub(crate) last_error: u32,
    pub(crate) gles1: Gles1State,
}

impl Gles2Context {
    pub(crate) fn new(width: u32, height: u32) -> Self {
        Self {
            framebuffer: Framebuffer::new(width, height),
            raster_state: RasterState {
                viewport: [0, 0, width as i32, height as i32],
                scissor_enabled: false,
                scissor: [0, 0, width as i32, height as i32],
                depth_test: false,
                depth_mask: true,
                depth_func: GL_LESS,
                depth_near: 0.0,
                depth_far: 1.0,
                blend_enabled: false,
                blend_src_rgb: GL_ONE,
                blend_dst_rgb: GL_ZERO,
                blend_src_alpha: GL_ONE,
                blend_dst_alpha: GL_ZERO,
                cull_enabled: false,
                cull_mode: GL_BACK,
                front_face_ccw: true,
                alpha_test: false,
                alpha_func: GL_ALWAYS,
                alpha_ref: 0.0,
            },
            clear_color: [0.0, 0.0, 0.0, 0.0],
            clear_depth: 1.0,
            next_id: 1,
            shaders: HashMap::new(),
            programs: HashMap::new(),
            buffers: HashMap::new(),
            textures: HashMap::new(),
            active_program: 0,
            bound_array_buffer: 0,
            bound_element_buffer: 0,
            active_texture_unit: 0,
            bound_textures: [0; MAX_TEXTURE_UNITS],
            vertex_attribs: std::array::from_fn(|_| VertexAttribState::default()),
            unpack_alignment: 4,
            last_error: 0,
            gles1: Gles1State::default(),
        }
    }

    pub(crate) fn resize_framebuffer(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        let changed = self.framebuffer.width != width || self.framebuffer.height != height;
        self.framebuffer.resize(width, height);
        if changed && self.raster_state.viewport == [0, 0, 0, 0] {
            self.raster_state.viewport = [0, 0, width as i32, height as i32];
        }
    }

    pub(crate) fn snapshot_top_down_rgba(&self) -> Arc<[u8]> {
        self.framebuffer.snapshot_top_down_rgba()
    }

    pub(crate) fn framebuffer_width(&self) -> u32 {
        self.framebuffer.width
    }

    pub(crate) fn framebuffer_height(&self) -> u32 {
        self.framebuffer.height
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    pub(crate) fn viewport(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.raster_state.viewport = [x, y, width.max(0), height.max(0)];
    }

    pub(crate) fn scissor(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.raster_state.scissor = [x, y, width.max(0), height.max(0)];
    }

    pub(crate) fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = [r, g, b, a];
    }

    pub(crate) fn clear(&mut self, mask: u32) {
        if mask & GL_COLOR_BUFFER_BIT != 0 {
            let [r, g, b, a] = self.clear_color;
            self.framebuffer.clear_color(r, g, b, a);
        }
        if mask & GL_DEPTH_BUFFER_BIT != 0 {
            self.framebuffer.clear_depth(self.clear_depth);
        }
    }

    pub(crate) fn set_capability(&mut self, cap: u32, enabled: bool) {
        match cap {
            GL_ALPHA_TEST => self.raster_state.alpha_test = enabled,
            GL_BLEND => self.raster_state.blend_enabled = enabled,
            GL_DEPTH_TEST => self.raster_state.depth_test = enabled,
            GL_SCISSOR_TEST => self.raster_state.scissor_enabled = enabled,
            GL_CULL_FACE => self.raster_state.cull_enabled = enabled,
            _ => {}
        }
    }

    pub(crate) fn alpha_func(&mut self, func: u32, ref_val: f32) {
        self.raster_state.alpha_func = func;
        self.raster_state.alpha_ref = ref_val.clamp(0.0, 1.0);
    }

    pub(crate) fn blend_func(&mut self, sfactor: u32, dfactor: u32) {
        self.raster_state.blend_src_rgb = sfactor;
        self.raster_state.blend_dst_rgb = dfactor;
        self.raster_state.blend_src_alpha = sfactor;
        self.raster_state.blend_dst_alpha = dfactor;
    }

    pub(crate) fn blend_func_separate(&mut self, sr: u32, dr: u32, sa: u32, da: u32) {
        self.raster_state.blend_src_rgb = sr;
        self.raster_state.blend_dst_rgb = dr;
        self.raster_state.blend_src_alpha = sa;
        self.raster_state.blend_dst_alpha = da;
    }

    pub(crate) fn front_face(&mut self, mode: u32) {
        match mode {
            GL_CCW => self.raster_state.front_face_ccw = true,
            GL_CW => self.raster_state.front_face_ccw = false,
            _ => {}
        }
    }

    pub(crate) fn cull_face(&mut self, mode: u32) {
        if matches!(mode, GL_FRONT | GL_BACK | GL_FRONT_AND_BACK) {
            self.raster_state.cull_mode = mode;
        }
    }

    pub(crate) fn depth_func(&mut self, func: u32) {
        self.raster_state.depth_func = func;
    }

    pub(crate) fn depth_mask(&mut self, flag: bool) {
        self.raster_state.depth_mask = flag;
    }

    pub(crate) fn clear_depthf(&mut self, depth: f32) {
        self.clear_depth = depth.clamp(0.0, 1.0);
    }

    pub(crate) fn depth_rangef(&mut self, near: f32, far: f32) {
        self.raster_state.depth_near = near.clamp(0.0, 1.0);
        self.raster_state.depth_far = far.clamp(0.0, 1.0);
    }

    pub(crate) fn create_shader(&mut self, shader_type: u32) -> u32 {
        if shader_type != GL_VERTEX_SHADER && shader_type != GL_FRAGMENT_SHADER {
            return 0;
        }
        let id = self.alloc_id();
        self.shaders.insert(
            id,
            ShaderObject {
                shader_type,
                source: String::new(),
                ast: None,
                compile_status: false,
                info_log: String::new(),
            },
        );
        id
    }

    pub(crate) fn shader_source(&mut self, shader: u32, source: String) {
        if let Some(obj) = self.shaders.get_mut(&shader) {
            obj.source = source;
        }
    }

    pub(crate) fn compile_shader(&mut self, shader: u32) {
        let Some(obj) = self.shaders.get_mut(&shader) else {
            return;
        };
        match parse_glsl(&obj.source) {
            Ok(ast) => {
                obj.ast = Some(ast);
                obj.compile_status = true;
                obj.info_log.clear();
            }
            Err(err) => {
                obj.ast = None;
                obj.compile_status = false;
                obj.info_log = err;
            }
        }
    }

    pub(crate) fn delete_shader(&mut self, shader: u32) {
        self.shaders.remove(&shader);
    }

    pub(crate) fn get_shader_iv(&self, shader: u32, pname: u32) -> i32 {
        let Some(obj) = self.shaders.get(&shader) else {
            return 0;
        };
        match pname {
            GL_COMPILE_STATUS => i32::from(obj.compile_status),
            0x8B84 => obj.info_log.len() as i32,
            _ => 0,
        }
    }

    pub(crate) fn get_shader_info_log(&self, shader: u32) -> String {
        self.shaders
            .get(&shader)
            .map(|s| s.info_log.clone())
            .unwrap_or_default()
    }

    pub(crate) fn create_program(&mut self) -> u32 {
        let id = self.alloc_id();
        self.programs.insert(id, ProgramObject::new());
        id
    }

    pub(crate) fn attach_shader(&mut self, program: u32, shader: u32) {
        let Some(shader_type) = self.shaders.get(&shader).map(|s| s.shader_type) else {
            return;
        };
        if let Some(prog) = self.programs.get_mut(&program) {
            if shader_type == GL_VERTEX_SHADER {
                prog.vertex_shader = Some(shader);
            } else if shader_type == GL_FRAGMENT_SHADER {
                prog.fragment_shader = Some(shader);
            }
        }
    }

    pub(crate) fn bind_attrib_location(&mut self, program: u32, index: u32, name: String) {
        if let Some(prog) = self.programs.get_mut(&program) {
            prog.bound_attribs.insert(name, index);
        }
    }

    pub(crate) fn link_program(&mut self, program: u32) {
        let (vs_id, fs_id) = match self.programs.get(&program) {
            Some(p) => (p.vertex_shader, p.fragment_shader),
            None => return,
        };
        let vs_ast = vs_id.and_then(|id| self.shaders.get(&id).and_then(|s| s.ast.clone()));
        let fs_ast = fs_id.and_then(|id| self.shaders.get(&id).and_then(|s| s.ast.clone()));
        let Some(prog) = self.programs.get_mut(&program) else {
            return;
        };
        let (Some(vs), Some(fs)) = (vs_ast, fs_ast) else {
            prog.link_status = false;
            prog.info_log = "missing compiled vertex or fragment shader".to_owned();
            return;
        };

        let mut active_attribs = Vec::new();
        let mut used_locs = std::collections::HashSet::new();
        for attr in &vs.attributes {
            if let Some(&loc) = prog.bound_attribs.get(&attr.name) {
                used_locs.insert(loc);
            }
        }
        let mut next_auto = 0u32;
        for attr in &vs.attributes {
            let loc = if let Some(&bound) = prog.bound_attribs.get(&attr.name) {
                bound
            } else {
                while used_locs.contains(&next_auto) {
                    next_auto += 1;
                }
                let chosen = next_auto;
                used_locs.insert(chosen);
                next_auto += 1;
                chosen
            };
            active_attribs.push(ActiveSymbol {
                name: attr.name.clone(),
                ty: attr.ty,
                location: loc,
            });
        }

        let mut active_uniforms = Vec::new();
        let mut seen_uniforms = std::collections::HashSet::new();
        let mut u_loc = 0u32;
        for u in vs.uniforms.iter().chain(fs.uniforms.iter()) {
            if seen_uniforms.insert(u.name.clone()) {
                active_uniforms.push(ActiveSymbol {
                    name: u.name.clone(),
                    ty: u.ty,
                    location: u_loc,
                });
                prog.uniform_values
                    .entry(u_loc)
                    .or_insert_with(|| u.ty.default_val());
                u_loc += 1;
            }
        }

        prog.fast_frag = detect_fast_frag(&fs);
        prog.vertex_ast = Some(vs);
        prog.fragment_ast = Some(fs);
        prog.active_attribs = active_attribs;
        prog.active_uniforms = active_uniforms;
        prog.link_status = true;
        prog.info_log.clear();
    }

    pub(crate) fn delete_program(&mut self, program: u32) {
        self.programs.remove(&program);
        if self.active_program == program {
            self.active_program = 0;
        }
    }

    pub(crate) fn use_program(&mut self, program: u32) {
        self.active_program = program;
    }

    pub(crate) fn get_program_iv(&self, program: u32, pname: u32) -> i32 {
        let Some(prog) = self.programs.get(&program) else {
            return 0;
        };
        match pname {
            GL_LINK_STATUS => i32::from(prog.link_status),
            GL_ACTIVE_UNIFORMS => prog.active_uniforms.len() as i32,
            GL_ACTIVE_ATTRIBUTES => prog.active_attribs.len() as i32,
            0x8B84 => prog.info_log.len() as i32,
            _ => 0,
        }
    }

    pub(crate) fn get_program_info_log(&self, program: u32) -> String {
        self.programs
            .get(&program)
            .map(|p| p.info_log.clone())
            .unwrap_or_default()
    }

    pub(crate) fn get_uniform_location(&self, program: u32, name: &str) -> i32 {
        self.programs
            .get(&program)
            .and_then(|p| p.active_uniforms.iter().find(|u| u.name == name))
            .map(|u| u.location as i32)
            .unwrap_or(-1)
    }

    pub(crate) fn get_attrib_location(&self, program: u32, name: &str) -> i32 {
        self.programs
            .get(&program)
            .and_then(|p| p.active_attribs.iter().find(|a| a.name == name))
            .map(|a| a.location as i32)
            .unwrap_or(-1)
    }

    pub(crate) fn set_uniform(&mut self, location: i32, val: GlslVal) {
        if location < 0 {
            return;
        }
        if let Some(prog) = self.programs.get_mut(&self.active_program) {
            prog.uniform_values.insert(location as u32, val);
        }
    }

    pub(crate) fn gen_buffers(&mut self, count: usize) -> Vec<u32> {
        let mut ids = Vec::with_capacity(count);
        for _ in 0..count {
            let id = self.alloc_id();
            self.buffers.insert(id, Vec::new());
            ids.push(id);
        }
        ids
    }

    pub(crate) fn delete_buffers(&mut self, ids: &[u32]) {
        for &id in ids {
            self.buffers.remove(&id);
            if self.bound_array_buffer == id {
                self.bound_array_buffer = 0;
            }
            if self.bound_element_buffer == id {
                self.bound_element_buffer = 0;
            }
        }
    }

    pub(crate) fn bind_buffer(&mut self, target: u32, buffer: u32) {
        match target {
            GL_ARRAY_BUFFER => self.bound_array_buffer = buffer,
            GL_ELEMENT_ARRAY_BUFFER => self.bound_element_buffer = buffer,
            _ => {}
        }
    }

    pub(crate) fn buffer_data(&mut self, target: u32, size: usize, data: Option<Vec<u8>>) {
        let id = match target {
            GL_ARRAY_BUFFER => self.bound_array_buffer,
            GL_ELEMENT_ARRAY_BUFFER => self.bound_element_buffer,
            _ => return,
        };
        if id == 0 {
            return;
        }
        let mut bytes = data.unwrap_or_default();
        bytes.resize(size, 0);
        self.buffers.insert(id, bytes);
    }

    pub(crate) fn buffer_sub_data(&mut self, target: u32, offset: usize, data: &[u8]) {
        let id = match target {
            GL_ARRAY_BUFFER => self.bound_array_buffer,
            GL_ELEMENT_ARRAY_BUFFER => self.bound_element_buffer,
            _ => return,
        };
        if let Some(buf) = self.buffers.get_mut(&id) {
            let end = offset.saturating_add(data.len()).min(buf.len());
            if offset < end {
                buf[offset..end].copy_from_slice(&data[..end - offset]);
            }
        }
    }

    pub(crate) fn gen_textures(&mut self, count: usize) -> Vec<u32> {
        let mut ids = Vec::with_capacity(count);
        for _ in 0..count {
            let id = self.alloc_id();
            self.textures.insert(id, Texture2D::new());
            ids.push(id);
        }
        ids
    }

    pub(crate) fn delete_textures(&mut self, ids: &[u32]) {
        for &id in ids {
            self.textures.remove(&id);
            for slot in &mut self.bound_textures {
                if *slot == id {
                    *slot = 0;
                }
            }
        }
    }

    pub(crate) fn active_texture(&mut self, texture: u32) {
        let idx = texture.saturating_sub(GL_TEXTURE0) as usize;
        if idx < MAX_TEXTURE_UNITS {
            self.active_texture_unit = idx;
        }
    }

    pub(crate) fn bind_texture(&mut self, target: u32, texture: u32) {
        if target == GL_TEXTURE_2D {
            self.bound_textures[self.active_texture_unit] = texture;
            if texture != 0 {
                self.textures.entry(texture).or_insert_with(Texture2D::new);
            }
        }
    }

    pub(crate) fn tex_parameter(&mut self, target: u32, pname: u32, param: u32) {
        if target != GL_TEXTURE_2D {
            return;
        }
        let id = self.bound_textures[self.active_texture_unit];
        if let Some(tex) = self.textures.get_mut(&id) {
            match pname {
                GL_TEXTURE_MIN_FILTER => tex.min_filter = param,
                GL_TEXTURE_MAG_FILTER => tex.mag_filter = param,
                GL_TEXTURE_WRAP_S => tex.wrap_s = param,
                GL_TEXTURE_WRAP_T => tex.wrap_t = param,
                _ => {}
            }
        }
    }

    pub(crate) fn tex_image_2d(
        &mut self,
        target: u32,
        width: u32,
        height: u32,
        format: u32,
        pixel_type: u32,
        pixels: Option<&[u8]>,
    ) {
        if target != GL_TEXTURE_2D {
            return;
        }
        let id = self.bound_textures[self.active_texture_unit];
        let rgba = pixels.map(|p| {
            convert_pixels_to_rgba(p, width, height, format, pixel_type, self.unpack_alignment)
        });
        self.textures
            .entry(id)
            .or_insert_with(Texture2D::new)
            .alloc(width, height, rgba);
    }

    pub(crate) fn tex_sub_image_2d(
        &mut self,
        target: u32,
        xoffset: u32,
        yoffset: u32,
        width: u32,
        height: u32,
        format: u32,
        pixel_type: u32,
        pixels: &[u8],
    ) {
        if target != GL_TEXTURE_2D {
            return;
        }
        let id = self.bound_textures[self.active_texture_unit];
        let rgba = convert_pixels_to_rgba(
            pixels,
            width,
            height,
            format,
            pixel_type,
            self.unpack_alignment,
        );
        if let Some(tex) = self.textures.get_mut(&id) {
            tex.sub_image(xoffset, yoffset, width, height, &rgba);
        }
    }

    pub(crate) fn tex_sub_image_2d_rgba(
        &mut self,
        target: u32,
        xoffset: u32,
        yoffset: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) {
        if target != GL_TEXTURE_2D {
            return;
        }
        let id = self.bound_textures[self.active_texture_unit];
        if let Some(tex) = self.textures.get_mut(&id) {
            tex.sub_image(xoffset, yoffset, width, height, rgba);
        }
    }

    pub(crate) fn enable_vertex_attrib_array(&mut self, index: u32, enabled: bool) {
        if let Some(slot) = self.vertex_attribs.get_mut(index as usize) {
            slot.enabled = enabled;
        }
    }

    pub(crate) fn vertex_attrib_pointer_vbo(
        &mut self,
        index: u32,
        size: usize,
        data_type: u32,
        normalized: bool,
        stride: usize,
        offset: usize,
    ) {
        if let Some(slot) = self.vertex_attribs.get_mut(index as usize) {
            slot.size = size;
            slot.data_type = data_type;
            slot.normalized = normalized;
            slot.stride = stride;
            slot.source = VertexAttribSource::VboOffset {
                buffer_id: self.bound_array_buffer,
                offset,
            };
        }
    }

    pub(crate) fn vertex_attrib_pointer_client(
        &mut self,
        index: u32,
        size: usize,
        data_type: u32,
        normalized: bool,
        stride: usize,
        data: Vec<u8>,
    ) {
        if let Some(slot) = self.vertex_attribs.get_mut(index as usize) {
            slot.size = size;
            slot.data_type = data_type;
            slot.normalized = normalized;
            slot.stride = stride;
            slot.source = VertexAttribSource::ClientBytes { data };
        }
    }

    pub(crate) fn draw_arrays(&mut self, mode: u32, first: usize, count: usize) {
        if count == 0 {
            return;
        }
        let indices: Vec<usize> = (first..first + count).collect();
        self.draw_indexed(mode, &indices);
    }

    pub(crate) fn draw_elements(&mut self, mode: u32, index_type: u32, raw_indices: &[u8]) {
        let indices: Vec<usize> = match index_type {
            GL_UNSIGNED_BYTE => raw_indices.iter().map(|&b| usize::from(b)).collect(),
            GL_UNSIGNED_SHORT => raw_indices
                .chunks_exact(2)
                .map(|c| usize::from(u16::from_le_bytes([c[0], c[1]])))
                .collect(),
            _ => return,
        };
        self.draw_indexed(mode, &indices);
    }

    fn read_attrib_vec4(&self, index: usize, vertex_idx: usize) -> [f32; 4] {
        let Some(slot) = self.vertex_attribs.get(index) else {
            return [0.0, 0.0, 0.0, 1.0];
        };
        if !slot.enabled {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let (bytes, base_offset): (&[u8], usize) = match &slot.source {
            VertexAttribSource::VboOffset { buffer_id, offset } => {
                match self.buffers.get(buffer_id) {
                    Some(buf) => (buf.as_slice(), *offset),
                    None => return [0.0, 0.0, 0.0, 1.0],
                }
            }
            VertexAttribSource::ClientBytes { data } => (data.as_slice(), 0),
            VertexAttribSource::None => return [0.0, 0.0, 0.0, 1.0],
        };
        let comp_bytes = match slot.data_type {
            GL_BYTE | GL_UNSIGNED_BYTE => 1,
            GL_SHORT | GL_UNSIGNED_SHORT => 2,
            _ => 4,
        };
        let stride = if slot.stride == 0 {
            slot.size * comp_bytes
        } else {
            slot.stride
        };
        let start = base_offset.saturating_add(vertex_idx.saturating_mul(stride));
        let mut out = [0.0f32, 0.0, 0.0, 1.0];
        for c in 0..slot.size.min(4) {
            let off = start + c * comp_bytes;
            let val = match slot.data_type {
                GL_FLOAT => bytes
                    .get(off..off + 4)
                    .map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
                    .unwrap_or(0.0),
                GL_FIXED => bytes
                    .get(off..off + 4)
                    .map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 65536.0)
                    .unwrap_or(0.0),
                GL_UNSIGNED_BYTE => {
                    let b = *bytes.get(off).unwrap_or(&0);
                    if slot.normalized {
                        f32::from(b) / 255.0
                    } else {
                        f32::from(b)
                    }
                }
                GL_BYTE => {
                    let b = *bytes.get(off).unwrap_or(&0) as i8;
                    if slot.normalized {
                        (f32::from(b) / 127.0).max(-1.0)
                    } else {
                        f32::from(b)
                    }
                }
                GL_UNSIGNED_SHORT => {
                    let v = bytes
                        .get(off..off + 2)
                        .map(|s| u16::from_le_bytes([s[0], s[1]]))
                        .unwrap_or(0);
                    if slot.normalized {
                        f32::from(v) / 65535.0
                    } else {
                        f32::from(v)
                    }
                }
                GL_SHORT => {
                    let v = bytes
                        .get(off..off + 2)
                        .map(|s| i16::from_le_bytes([s[0], s[1]]))
                        .unwrap_or(0);
                    if slot.normalized {
                        (f32::from(v) / 32767.0).max(-1.0)
                    } else {
                        f32::from(v)
                    }
                }
                _ => 0.0,
            };
            out[c] = val;
        }
        out
    }

    fn draw_indexed(&mut self, mode: u32, indices: &[usize]) {
        let Some(prog) = self.programs.get(&self.active_program).cloned() else {
            return;
        };
        if !prog.link_status {
            return;
        }
        let (Some(vs_ast), Some(fs_ast)) = (&prog.vertex_ast, &prog.fragment_ast) else {
            return;
        };

        let mut uniform_map: HashMap<String, GlslVal> = HashMap::new();
        for u in &prog.active_uniforms {
            let val = prog
                .uniform_values
                .get(&u.location)
                .copied()
                .unwrap_or_else(|| u.ty.default_val());
            uniform_map.insert(u.name.clone(), val);
        }

        let bound_tex_refs: Vec<Option<&Texture2D>> = self
            .bound_textures
            .iter()
            .map(|id| {
                if *id == 0 {
                    None
                } else {
                    self.textures.get(id)
                }
            })
            .collect();

        let mut shaded = Vec::with_capacity(indices.len());
        for &v_idx in indices {
            let mut env = EvalEnv {
                vars: uniform_map.clone(),
                textures: &bound_tex_refs,
                functions: &vs_ast.functions,
                discarded: false,
            };
            for attr in &prog.active_attribs {
                let raw = self.read_attrib_vec4(attr.location as usize, v_idx);
                let val = match attr.ty {
                    GlslType::Float => GlslVal::Float(raw[0]),
                    GlslType::Vec2 => GlslVal::Vec2([raw[0], raw[1]]),
                    GlslType::Vec3 => GlslVal::Vec3([raw[0], raw[1], raw[2]]),
                    _ => GlslVal::Vec4(raw),
                };
                env.vars.insert(attr.name.clone(), val);
            }
            env.exec_main();
            let clip_pos = env
                .vars
                .get("gl_Position")
                .copied()
                .map(GlslVal::as_vec4)
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let mut varyings = Vec::with_capacity(vs_ast.varyings.len());
            for v in &vs_ast.varyings {
                let dims = match v.ty {
                    GlslType::Float => 1,
                    GlslType::Vec2 => 2,
                    GlslType::Vec3 => 3,
                    _ => 4,
                };
                let val = env
                    .vars
                    .get(&v.name)
                    .copied()
                    .map(GlslVal::as_vec4)
                    .unwrap_or([0.0; 4]);
                varyings.push((v.name.clone(), val, dims));
            }
            shaded.push(ShadedVertex { clip_pos, varyings });
        }

        let raster_state = self.raster_state;
        let fast_frag = prog.fast_frag.as_ref();
        let textures_snapshot: Vec<Option<Texture2D>> = self
            .bound_textures
            .iter()
            .map(|id| {
                if *id == 0 {
                    None
                } else {
                    self.textures.get(id).cloned()
                }
            })
            .collect();
        let tex_refs: Vec<Option<&Texture2D>> =
            textures_snapshot.iter().map(|t| t.as_ref()).collect();

        match mode {
            GL_TRIANGLES => {
                for tri in shaded.chunks_exact(3) {
                    rasterize_triangle(
                        &mut self.framebuffer,
                        &tri[0],
                        &tri[1],
                        &tri[2],
                        &raster_state,
                        fs_ast,
                        fast_frag,
                        &uniform_map,
                        &tex_refs,
                    );
                }
            }
            GL_TRIANGLE_STRIP => {
                for i in 0..shaded.len().saturating_sub(2) {
                    let (a, b, c) = if i & 1 == 0 {
                        (&shaded[i], &shaded[i + 1], &shaded[i + 2])
                    } else {
                        (&shaded[i + 1], &shaded[i], &shaded[i + 2])
                    };
                    rasterize_triangle(
                        &mut self.framebuffer,
                        a,
                        b,
                        c,
                        &raster_state,
                        fs_ast,
                        fast_frag,
                        &uniform_map,
                        &tex_refs,
                    );
                }
            }
            GL_TRIANGLE_FAN => {
                for i in 1..shaded.len().saturating_sub(1) {
                    rasterize_triangle(
                        &mut self.framebuffer,
                        &shaded[0],
                        &shaded[i],
                        &shaded[i + 1],
                        &raster_state,
                        fs_ast,
                        fast_frag,
                        &uniform_map,
                        &tex_refs,
                    );
                }
            }
            GL_POINTS | GL_LINES | GL_LINE_STRIP | GL_LINE_LOOP => {
                for v in &shaded {
                    if v.clip_pos[3].abs() < 1e-6 {
                        continue;
                    }
                    let inv_w = 1.0 / v.clip_pos[3];
                    let sx = (raster_state.viewport[0] as f32
                        + (v.clip_pos[0] * inv_w * 0.5 + 0.5) * raster_state.viewport[2] as f32)
                        as i32;
                    let sy = (raster_state.viewport[1] as f32
                        + (v.clip_pos[1] * inv_w * 0.5 + 0.5) * raster_state.viewport[3] as f32)
                        as i32;
                    if sx >= 0
                        && sy >= 0
                        && (sx as u32) < self.framebuffer.width
                        && (sy as u32) < self.framebuffer.height
                    {
                        let p_idx =
                            ((sy as usize) * (self.framebuffer.width as usize) + (sx as usize)) * 4;
                        self.framebuffer.color[p_idx..p_idx + 4].copy_from_slice(&[255; 4]);
                    }
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn convert_pixels_to_rgba(
    src: &[u8],
    width: u32,
    height: u32,
    format: u32,
    pixel_type: u32,
    unpack_alignment: u32,
) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let mut out = vec![0u8; w.saturating_mul(h).saturating_mul(4)];
    let align = unpack_alignment.max(1) as usize;
    let bpp = match (format, pixel_type) {
        (GL_RGBA, GL_UNSIGNED_BYTE) => 4,
        (GL_RGB, GL_UNSIGNED_BYTE) => 3,
        (GL_LUMINANCE_ALPHA, GL_UNSIGNED_BYTE) => 2,
        (GL_ALPHA | GL_LUMINANCE, GL_UNSIGNED_BYTE) => 1,
        (_, GL_UNSIGNED_SHORT_4_4_4_4 | GL_UNSIGNED_SHORT_5_5_5_1 | GL_UNSIGNED_SHORT_5_6_5) => 2,
        _ => 4,
    };
    let raw_row = w * bpp;
    let src_stride = (raw_row + align - 1) / align * align;

    for y in 0..h {
        let row_base = y * src_stride;
        for x in 0..w {
            let s = row_base + x * bpp;
            let d = (y * w + x) * 4;
            let rgba = match (format, pixel_type) {
                (GL_RGBA, GL_UNSIGNED_BYTE) => {
                    if s + 4 <= src.len() {
                        [src[s], src[s + 1], src[s + 2], src[s + 3]]
                    } else {
                        [0, 0, 0, 255]
                    }
                }
                (GL_RGB, GL_UNSIGNED_BYTE) => {
                    if s + 3 <= src.len() {
                        [src[s], src[s + 1], src[s + 2], 255]
                    } else {
                        [0, 0, 0, 255]
                    }
                }
                (GL_ALPHA, GL_UNSIGNED_BYTE) => {
                    let a = *src.get(s).unwrap_or(&0);
                    [0, 0, 0, a]
                }
                (GL_LUMINANCE, GL_UNSIGNED_BYTE) => {
                    let l = *src.get(s).unwrap_or(&0);
                    [l, l, l, 255]
                }
                (GL_LUMINANCE_ALPHA, GL_UNSIGNED_BYTE) => {
                    let l = *src.get(s).unwrap_or(&0);
                    let a = *src.get(s + 1).unwrap_or(&255);
                    [l, l, l, a]
                }
                (_, GL_UNSIGNED_SHORT_5_6_5) => {
                    let v = src
                        .get(s..s + 2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .unwrap_or(0);
                    let r = (((v >> 11) & 0x1F) * 255 / 31) as u8;
                    let g = (((v >> 5) & 0x3F) * 255 / 63) as u8;
                    let b = ((v & 0x1F) * 255 / 31) as u8;
                    [r, g, b, 255]
                }
                (_, GL_UNSIGNED_SHORT_4_4_4_4) => {
                    let v = src
                        .get(s..s + 2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .unwrap_or(0);
                    let r = (((v >> 12) & 0xF) * 17) as u8;
                    let g = (((v >> 8) & 0xF) * 17) as u8;
                    let b = (((v >> 4) & 0xF) * 17) as u8;
                    let a = ((v & 0xF) * 17) as u8;
                    [r, g, b, a]
                }
                (_, GL_UNSIGNED_SHORT_5_5_5_1) => {
                    let v = src
                        .get(s..s + 2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .unwrap_or(0);
                    let r = (((v >> 11) & 0x1F) * 255 / 31) as u8;
                    let g = (((v >> 6) & 0x1F) * 255 / 31) as u8;
                    let b = (((v >> 1) & 0x1F) * 255 / 31) as u8;
                    let a = if (v & 1) != 0 { 255 } else { 0 };
                    [r, g, b, a]
                }
                _ => [0, 0, 0, 255],
            };
            out[d..d + 4].copy_from_slice(&rgba);
        }
    }
    out
}
