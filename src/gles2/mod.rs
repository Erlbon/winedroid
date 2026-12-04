pub(crate) mod context;
pub(crate) mod glsl;
pub(crate) mod raster;

pub(crate) use context::Gles2Context;

#[cfg(test)]
mod tests {
    use super::context::*;
    use super::glsl::{GlslVal, GL_FLOAT};
    use super::raster::{GL_ONE_MINUS_SRC_ALPHA, GL_SRC_ALPHA};
    use super::Gles2Context;

    #[test]
    fn gles2_textured_quad_renders_expected_rgba_pixels() {
        // cite: frameworks-base android_opengl_GLES20.cpp#glCreateShader, glCompileShader, glLinkProgram, glTexImage2D, glDrawArrays
        let mut ctx = Gles2Context::new(4, 4);
        ctx.viewport(0, 0, 4, 4);
        ctx.set_clear_color(0.0, 0.0, 0.0, 1.0);
        ctx.clear(0x4000);

        let vs = ctx.create_shader(GL_VERTEX_SHADER);
        ctx.shader_source(
            vs,
            "uniform mat4 u_mvp;\nattribute vec4 a_pos;\nattribute vec2 a_uv;\nvarying vec2 v_uv;\nvoid main() {\n  v_uv = a_uv;\n  gl_Position = u_mvp * a_pos;\n}".to_owned(),
        );
        ctx.compile_shader(vs);
        assert_eq!(ctx.get_shader_iv(vs, GL_COMPILE_STATUS), 1);

        let fs = ctx.create_shader(GL_FRAGMENT_SHADER);
        ctx.shader_source(
            fs,
            "precision mediump float;\nuniform sampler2D u_tex;\nvarying vec2 v_uv;\nvoid main() {\n  gl_FragColor = texture2D(u_tex, v_uv);\n}".to_owned(),
        );
        ctx.compile_shader(fs);
        assert_eq!(ctx.get_shader_iv(fs, GL_COMPILE_STATUS), 1);

        let prog = ctx.create_program();
        ctx.attach_shader(prog, vs);
        ctx.attach_shader(prog, fs);
        ctx.bind_attrib_location(prog, 0, "a_pos".to_owned());
        ctx.bind_attrib_location(prog, 1, "a_uv".to_owned());
        ctx.link_program(prog);
        assert_eq!(ctx.get_program_iv(prog, GL_LINK_STATUS), 1);
        assert_eq!(ctx.get_program_iv(prog, GL_ACTIVE_ATTRIBUTES), 2);
        assert_eq!(ctx.get_program_iv(prog, GL_ACTIVE_UNIFORMS), 2);
        assert_eq!(ctx.get_attrib_location(prog, "a_pos"), 0);
        assert_eq!(ctx.get_attrib_location(prog, "a_uv"), 1);

        let u_mvp = ctx.get_uniform_location(prog, "u_mvp");
        let u_tex = ctx.get_uniform_location(prog, "u_tex");
        assert!(u_mvp >= 0 && u_tex >= 0);

        ctx.use_program(prog);
        let identity = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        ctx.set_uniform(u_mvp, GlslVal::Mat4(identity));
        ctx.set_uniform(u_tex, GlslVal::Int(0));

        let tex = ctx.gen_textures(1)[0];
        ctx.active_texture(GL_TEXTURE0);
        ctx.bind_texture(GL_TEXTURE_2D, tex);
        ctx.tex_parameter(GL_TEXTURE_2D, 0x2801, 0x2600);
        ctx.tex_parameter(GL_TEXTURE_2D, 0x2800, 0x2600);
        let texels = [
            255u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
        ];
        ctx.tex_image_2d(
            GL_TEXTURE_2D,
            2,
            2,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            Some(&texels),
        );

        let verts: [f32; 16] = [
            -1.0, -1.0, 0.0, 0.0, 1.0, -1.0, 1.0, 0.0, -1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ];
        let mut bytes = Vec::with_capacity(verts.len() * 4);
        for v in verts {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        let vbo = ctx.gen_buffers(1)[0];
        ctx.bind_buffer(GL_ARRAY_BUFFER, vbo);
        ctx.buffer_data(GL_ARRAY_BUFFER, bytes.len(), Some(bytes));

        ctx.enable_vertex_attrib_array(0, true);
        ctx.vertex_attrib_pointer_vbo(0, 2, GL_FLOAT, false, 16, 0);
        ctx.enable_vertex_attrib_array(1, true);
        ctx.vertex_attrib_pointer_vbo(1, 2, GL_FLOAT, false, 16, 8);

        ctx.draw_arrays(GL_TRIANGLE_STRIP, 0, 4);

        let rgba = ctx.snapshot_top_down_rgba();
        assert_eq!(rgba.len(), 4 * 4 * 4);
        assert_eq!(&rgba[0..4], &[0, 0, 255, 255]);
        assert_eq!(&rgba[12..16], &[255, 255, 0, 255]);
        let bottom_row = 3 * 4 * 4;
        assert_eq!(&rgba[bottom_row..bottom_row + 4], &[255, 0, 0, 255]);
        assert_eq!(&rgba[bottom_row + 12..bottom_row + 16], &[0, 255, 0, 255]);
    }

    #[test]
    fn gles2_alpha_blend_and_scissor_match_spec() {
        // cite: frameworks-base android_opengl_GLES20.cpp#glEnable, glBlendFunc, glScissor, glDrawElements
        let mut ctx = Gles2Context::new(4, 4);
        ctx.viewport(0, 0, 4, 4);
        ctx.set_clear_color(0.0, 0.0, 1.0, 1.0);
        ctx.clear(0x4000);

        let vs = ctx.create_shader(GL_VERTEX_SHADER);
        ctx.shader_source(
            vs,
            "attribute vec4 a_pos;\nvoid main() {\n  gl_Position = a_pos;\n}".to_owned(),
        );
        ctx.compile_shader(vs);
        let fs = ctx.create_shader(GL_FRAGMENT_SHADER);
        ctx.shader_source(
            fs,
            "precision mediump float;\nuniform vec4 u_color;\nvoid main() {\n  gl_FragColor = u_color;\n}".to_owned(),
        );
        ctx.compile_shader(fs);
        let prog = ctx.create_program();
        ctx.attach_shader(prog, vs);
        ctx.attach_shader(prog, fs);
        ctx.bind_attrib_location(prog, 0, "a_pos".to_owned());
        ctx.link_program(prog);
        ctx.use_program(prog);
        let u_color = ctx.get_uniform_location(prog, "u_color");
        ctx.set_uniform(u_color, GlslVal::Vec4([1.0, 0.0, 0.0, 0.5]));

        ctx.set_capability(GL_BLEND, true);
        ctx.blend_func(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        ctx.set_capability(GL_SCISSOR_TEST, true);
        ctx.scissor(0, 0, 2, 2);

        let verts: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
        let mut vbytes = Vec::new();
        for v in verts {
            vbytes.extend_from_slice(&v.to_le_bytes());
        }
        let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];
        let mut ibytes = Vec::new();
        for i in indices {
            ibytes.extend_from_slice(&i.to_le_bytes());
        }
        ctx.enable_vertex_attrib_array(0, true);
        ctx.vertex_attrib_pointer_client(0, 2, GL_FLOAT, false, 8, vbytes);
        ctx.draw_elements(GL_TRIANGLES, GL_UNSIGNED_SHORT, &ibytes);

        let rgba = ctx.snapshot_top_down_rgba();
        assert_eq!(&rgba[0..4], &[0, 0, 255, 255]);
        let bottom_row = 3 * 4 * 4;
        assert!((rgba[bottom_row] as i32 - 128).abs() <= 2);
        assert_eq!(rgba[bottom_row + 1], 0);
        assert!((rgba[bottom_row + 2] as i32 - 128).abs() <= 2);
    }
}
