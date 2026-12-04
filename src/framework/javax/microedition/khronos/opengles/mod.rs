mod constants;
mod handlers;

use crate::framework::{FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC};

use constants::{GL10_STATIC_FIELDS, GL11_STATIC_FIELDS};
use handlers::*;

const GL10_METHODS: [MethodSpec; 61] = [
    MethodSpec {
        name: "glMatrixMode",
        proto: "(I)V",
        handler: gl_matrix_mode,
    },
    MethodSpec {
        name: "glLoadIdentity",
        proto: "()V",
        handler: gl_load_identity,
    },
    MethodSpec {
        name: "glPushMatrix",
        proto: "()V",
        handler: gl_push_matrix,
    },
    MethodSpec {
        name: "glPopMatrix",
        proto: "()V",
        handler: gl_pop_matrix,
    },
    MethodSpec {
        name: "glLoadMatrixf",
        proto: "([FI)V",
        handler: gl_load_matrixf_array,
    },
    MethodSpec {
        name: "glLoadMatrixf",
        proto: "(Ljava/nio/FloatBuffer;)V",
        handler: gl_load_matrixf_buffer,
    },
    MethodSpec {
        name: "glMultMatrixf",
        proto: "([FI)V",
        handler: gl_mult_matrixf_array,
    },
    MethodSpec {
        name: "glMultMatrixf",
        proto: "(Ljava/nio/FloatBuffer;)V",
        handler: gl_mult_matrixf_buffer,
    },
    MethodSpec {
        name: "glTranslatef",
        proto: "(FFF)V",
        handler: gl_translatef,
    },
    MethodSpec {
        name: "glRotatef",
        proto: "(FFFF)V",
        handler: gl_rotatef,
    },
    MethodSpec {
        name: "glScalef",
        proto: "(FFF)V",
        handler: gl_scalef,
    },
    MethodSpec {
        name: "glOrthof",
        proto: "(FFFFFF)V",
        handler: gl_orthof,
    },
    MethodSpec {
        name: "glFrustumf",
        proto: "(FFFFFF)V",
        handler: gl_frustumf,
    },
    MethodSpec {
        name: "glViewport",
        proto: "(IIII)V",
        handler: gl_viewport,
    },
    MethodSpec {
        name: "glScissor",
        proto: "(IIII)V",
        handler: gl_scissor,
    },
    MethodSpec {
        name: "glClearColor",
        proto: "(FFFF)V",
        handler: gl_clear_color,
    },
    MethodSpec {
        name: "glClearDepthf",
        proto: "(F)V",
        handler: gl_clear_depthf,
    },
    MethodSpec {
        name: "glClear",
        proto: "(I)V",
        handler: gl_clear,
    },
    MethodSpec {
        name: "glEnable",
        proto: "(I)V",
        handler: gl_enable,
    },
    MethodSpec {
        name: "glDisable",
        proto: "(I)V",
        handler: gl_disable,
    },
    MethodSpec {
        name: "glFrontFace",
        proto: "(I)V",
        handler: gl_front_face,
    },
    MethodSpec {
        name: "glCullFace",
        proto: "(I)V",
        handler: gl_cull_face,
    },
    MethodSpec {
        name: "glDepthFunc",
        proto: "(I)V",
        handler: gl_depth_func,
    },
    MethodSpec {
        name: "glDepthMask",
        proto: "(Z)V",
        handler: gl_depth_mask,
    },
    MethodSpec {
        name: "glDepthRangef",
        proto: "(FF)V",
        handler: gl_depth_rangef,
    },
    MethodSpec {
        name: "glBlendFunc",
        proto: "(II)V",
        handler: gl_blend_func,
    },
    MethodSpec {
        name: "glColor4f",
        proto: "(FFFF)V",
        handler: gl_color_4f,
    },
    MethodSpec {
        name: "glColorMask",
        proto: "(ZZZZ)V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glHint",
        proto: "(II)V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glShadeModel",
        proto: "(I)V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glLineWidth",
        proto: "(F)V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glPointSize",
        proto: "(F)V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glAlphaFunc",
        proto: "(IF)V",
        handler: gl_alpha_func,
    },
    MethodSpec {
        name: "glAlphaFuncx",
        proto: "(II)V",
        handler: gl_alpha_func_x,
    },
    MethodSpec {
        name: "glTexEnvf",
        proto: "(IIF)V",
        handler: gl_tex_env_f,
    },
    MethodSpec {
        name: "glTexEnvi",
        proto: "(III)V",
        handler: gl_tex_env_i,
    },
    MethodSpec {
        name: "glTexEnvx",
        proto: "(III)V",
        handler: gl_tex_env_i,
    },
    MethodSpec {
        name: "glFlush",
        proto: "()V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glFinish",
        proto: "()V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glGetString",
        proto: "(I)Ljava/lang/String;",
        handler: gl_get_string,
    },
    MethodSpec {
        name: "glGetError",
        proto: "()I",
        handler: gl_get_error,
    },
    MethodSpec {
        name: "glGetIntegerv",
        proto: "(I[II)V",
        handler: gl_get_integerv,
    },
    MethodSpec {
        name: "glGenTextures",
        proto: "(I[II)V",
        handler: gl_gen_textures,
    },
    MethodSpec {
        name: "glDeleteTextures",
        proto: "(I[II)V",
        handler: gl_delete_textures,
    },
    MethodSpec {
        name: "glActiveTexture",
        proto: "(I)V",
        handler: gl_active_texture,
    },
    MethodSpec {
        name: "glClientActiveTexture",
        proto: "(I)V",
        handler: noop_void,
    },
    MethodSpec {
        name: "glBindTexture",
        proto: "(II)V",
        handler: gl_bind_texture,
    },
    MethodSpec {
        name: "glTexParameterf",
        proto: "(IIF)V",
        handler: gl_tex_parameterf,
    },
    MethodSpec {
        name: "glTexParameteri",
        proto: "(III)V",
        handler: gl_tex_parameteri,
    },
    MethodSpec {
        name: "glTexParameterx",
        proto: "(III)V",
        handler: gl_tex_parameteri,
    },
    MethodSpec {
        name: "glPixelStorei",
        proto: "(II)V",
        handler: gl_pixel_storei,
    },
    MethodSpec {
        name: "glTexImage2D",
        proto: "(IIIIIIIILjava/nio/Buffer;)V",
        handler: gl_tex_image_2d,
    },
    MethodSpec {
        name: "glTexSubImage2D",
        proto: "(IIIIIIIILjava/nio/Buffer;)V",
        handler: gl_tex_sub_image_2d,
    },
    MethodSpec {
        name: "glEnableClientState",
        proto: "(I)V",
        handler: gl_enable_client_state,
    },
    MethodSpec {
        name: "glDisableClientState",
        proto: "(I)V",
        handler: gl_disable_client_state,
    },
    MethodSpec {
        name: "glVertexPointer",
        proto: "(IIILjava/nio/Buffer;)V",
        handler: gl_vertex_pointer_buffer,
    },
    MethodSpec {
        name: "glTexCoordPointer",
        proto: "(IIILjava/nio/Buffer;)V",
        handler: gl_tex_coord_pointer_buffer,
    },
    MethodSpec {
        name: "glColorPointer",
        proto: "(IIILjava/nio/Buffer;)V",
        handler: gl_color_pointer_buffer,
    },
    MethodSpec {
        name: "glNormalPointer",
        proto: "(IILjava/nio/Buffer;)V",
        handler: gl_normal_pointer_buffer,
    },
    MethodSpec {
        name: "glDrawArrays",
        proto: "(III)V",
        handler: gl_draw_arrays,
    },
    MethodSpec {
        name: "glDrawElements",
        proto: "(IIILjava/nio/Buffer;)V",
        handler: gl_draw_elements_buffer,
    },
];

const GL11_EXTRA_METHODS: [MethodSpec; 10] = [
    MethodSpec {
        name: "glVertexPointer",
        proto: "(IIII)V",
        handler: gl_vertex_pointer_vbo,
    },
    MethodSpec {
        name: "glTexCoordPointer",
        proto: "(IIII)V",
        handler: gl_tex_coord_pointer_vbo,
    },
    MethodSpec {
        name: "glColorPointer",
        proto: "(IIII)V",
        handler: gl_color_pointer_vbo,
    },
    MethodSpec {
        name: "glNormalPointer",
        proto: "(III)V",
        handler: gl_normal_pointer_vbo,
    },
    MethodSpec {
        name: "glDrawElements",
        proto: "(IIII)V",
        handler: gl_draw_elements_vbo,
    },
    MethodSpec {
        name: "glGenBuffers",
        proto: "(I[II)V",
        handler: gl_gen_buffers,
    },
    MethodSpec {
        name: "glDeleteBuffers",
        proto: "(I[II)V",
        handler: gl_delete_buffers,
    },
    MethodSpec {
        name: "glBindBuffer",
        proto: "(II)V",
        handler: gl_bind_buffer,
    },
    MethodSpec {
        name: "glBufferData",
        proto: "(IILjava/nio/Buffer;I)V",
        handler: gl_buffer_data,
    },
    MethodSpec {
        name: "glBufferSubData",
        proto: "(IIILjava/nio/Buffer;)V",
        handler: gl_buffer_sub_data,
    },
];

const fn concat_methods<const A: usize, const B: usize, const N: usize>(
    a: &[MethodSpec; A],
    b: &[MethodSpec; B],
) -> [MethodSpec; N] {
    let mut out = [a[0]; N];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    let mut j = 0;
    while j < B {
        out[A + j] = b[j];
        j += 1;
    }
    out
}

const GL11_METHODS: [MethodSpec; 71] = concat_methods(&GL10_METHODS, &GL11_EXTRA_METHODS);

// cite: frameworks-base com_google_android_gles_jni_GLImpl.cpp#glClear, glMatrixMode, glLoadIdentity, glPushMatrix, glPopMatrix, glTranslatef, glRotatef, glScalef, glOrthof, glFrustumf, glVertexPointerBounds, glTexCoordPointerBounds, glColorPointerBounds, glNormalPointerBounds, glDrawArrays, glDrawElements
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
        static_fields: GL10_STATIC_FIELDS,
        instance_fields: &[],
        methods: &GL10_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljavax/microedition/khronos/opengles/GL11;",
        superclass: None,
        interfaces: &[
            "Ljavax/microedition/khronos/opengles/GL10;",
            "Ljavax/microedition/khronos/opengles/GL;",
        ],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: GL11_STATIC_FIELDS,
        instance_fields: &[],
        methods: &GL11_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Lcom/google/android/gles_jni/GLImpl;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljavax/microedition/khronos/opengles/GL11;",
            "Ljavax/microedition/khronos/opengles/GL10;",
            "Ljavax/microedition/khronos/opengles/GL;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &GL11_METHODS,
    },
];
