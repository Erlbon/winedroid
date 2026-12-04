use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::{
    GlSurfaceViewState, GLSURFACEVIEW_RENDERMODE_CONTINUOUSLY, GLSURFACEVIEW_RENDERMODE_WHEN_DIRTY,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC, ACC_STATIC,
};

// cite: cts GLSurfaceViewCtsActivity.java#GLSurfaceView, onResume, onPause
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/opengl/GLSurfaceView;",
        superclass: Some("Landroid/view/SurfaceView;"),
        interfaces: &["Landroid/view/SurfaceHolder$Callback2;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "RENDERMODE_WHEN_DIRTY",
                type_descriptor: "I",
                value: StaticFieldValue::Int(GLSURFACEVIEW_RENDERMODE_WHEN_DIRTY),
            },
            StaticFieldSpec {
                name: "RENDERMODE_CONTINUOUSLY",
                type_descriptor: "I",
                value: StaticFieldValue::Int(GLSURFACEVIEW_RENDERMODE_CONTINUOUSLY),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: gl_surface_view_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: gl_surface_view_init,
            },
            MethodSpec {
                name: "setEGLContextClientVersion",
                proto: "(I)V",
                handler: set_egl_context_client_version,
            },
            MethodSpec {
                name: "setEGLConfigChooser",
                proto: "(Landroid/opengl/GLSurfaceView$EGLConfigChooser;)V",
                handler: set_egl_config_chooser_object,
            },
            MethodSpec {
                name: "setEGLConfigChooser",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setEGLConfigChooser",
                proto: "(IIIIII)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setRenderer",
                proto: "(Landroid/opengl/GLSurfaceView$Renderer;)V",
                handler: set_renderer,
            },
            MethodSpec {
                name: "setRenderMode",
                proto: "(I)V",
                handler: set_render_mode,
            },
            MethodSpec {
                name: "getRenderMode",
                proto: "()I",
                handler: get_render_mode,
            },
            MethodSpec {
                name: "requestRender",
                proto: "()V",
                handler: request_render,
            },
            MethodSpec {
                name: "queueEvent",
                proto: "(Ljava/lang/Runnable;)V",
                handler: queue_event,
            },
            MethodSpec {
                name: "onResume",
                proto: "()V",
                handler: on_resume,
            },
            MethodSpec {
                name: "onPause",
                proto: "()V",
                handler: on_pause,
            },
            MethodSpec {
                name: "setPreserveEGLContextOnPause",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setDebugFlags",
                proto: "(I)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/opengl/GLSurfaceView$Renderer;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "onSurfaceCreated",
                proto: "(Ljavax/microedition/khronos/opengles/GL10;Ljavax/microedition/khronos/egl/EGLConfig;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onSurfaceChanged",
                proto: "(Ljavax/microedition/khronos/opengles/GL10;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDrawFrame",
                proto: "(Ljavax/microedition/khronos/opengles/GL10;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/opengl/GLSurfaceView$EGLConfigChooser;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "chooseConfig",
            proto: "(Ljavax/microedition/khronos/egl/EGL10;Ljavax/microedition/khronos/egl/EGLDisplay;)Ljavax/microedition/khronos/egl/EGLConfig;",
            handler: noop_null,
        }],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn noop_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn ensure_surface_entry<'a>(
    gles: &'a mut crate::framework::state::GlesState,
    key: String,
    view: &DexValue,
) -> &'a mut GlSurfaceViewState {
    gles.gl_surface_views
        .entry(key)
        .or_insert_with(|| GlSurfaceViewState::new(view.clone()))
}

fn gl_surface_view_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let key = call.value_identity_key(receiver);
    ensure_surface_entry(&mut call.gles_mut(), key, receiver);
    Ok(Some(DexExecutionResult::Void))
}

fn set_egl_context_client_version(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(version)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut gles = call.gles_mut();
    ensure_surface_entry(&mut gles, key, receiver).client_version = *version;
    Ok(Some(DexExecutionResult::Void))
}

fn set_egl_config_chooser_object(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, chooser]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut gles = call.gles_mut();
    ensure_surface_entry(&mut gles, key, receiver).config_chooser =
        (!matches!(chooser, DexValue::Null)).then(|| chooser.clone());
    Ok(Some(DexExecutionResult::Void))
}

fn set_renderer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, renderer]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut gles = call.gles_mut();
    let state = ensure_surface_entry(&mut gles, key, receiver);
    state.renderer = (!matches!(renderer, DexValue::Null)).then(|| renderer.clone());
    state.resumed = true;
    state.dirty = true;
    drop(gles);
    call.view_mut().request_draw_traversal();
    Ok(Some(DexExecutionResult::Void))
}

fn set_render_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(mode)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut gles = call.gles_mut();
    ensure_surface_entry(&mut gles, key, receiver).render_mode = *mode;
    Ok(Some(DexExecutionResult::Void))
}

fn get_render_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mode = call
        .gles()
        .gl_surface_views
        .get(&key)
        .map(|s| s.render_mode)
        .unwrap_or(GLSURFACEVIEW_RENDERMODE_CONTINUOUSLY);
    Ok(Some(DexExecutionResult::Int(mode)))
}

fn request_render(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    {
        let mut gles = call.gles_mut();
        ensure_surface_entry(&mut gles, key, receiver).dirty = true;
    }
    call.view_mut().request_draw_traversal();
    Ok(Some(DexExecutionResult::Void))
}

fn queue_event(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, runnable]) = call.args() else {
        return Ok(None);
    };
    if matches!(runnable, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = call.value_identity_key(receiver);
    {
        let mut gles = call.gles_mut();
        ensure_surface_entry(&mut gles, key, receiver)
            .queued_events
            .push(runnable.clone());
    }
    call.view_mut().request_draw_traversal();
    Ok(Some(DexExecutionResult::Void))
}

fn on_resume(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    {
        let mut gles = call.gles_mut();
        let state = ensure_surface_entry(&mut gles, key, receiver);
        state.resumed = true;
        state.dirty = true;
    }
    call.view_mut().request_draw_traversal();
    Ok(Some(DexExecutionResult::Void))
}

fn on_pause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut gles = call.gles_mut();
    ensure_surface_entry(&mut gles, key, receiver).resumed = false;
    Ok(Some(DexExecutionResult::Void))
}
