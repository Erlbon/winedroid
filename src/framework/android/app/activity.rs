use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

use super::action_bar::get_action_bar_shared;

// cite: frameworks-base Activity.java#Activity
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/app/Activity;",
    superclass: Some("Landroid/view/ContextThemeWrapper;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Activity.java#Activity
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Activity.java#onCreate, onStart, onResume
        MethodSpec {
            name: "onCreate",
            proto: "(Landroid/os/Bundle;)V",
            handler: activity_on_create,
        },
        MethodSpec {
            name: "onStart",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "onResume",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Activity.java#onCreateOptionsMenu
        MethodSpec {
            name: "onCreateOptionsMenu",
            proto: "(Landroid/view/Menu;)Z",
            handler: return_one,
        },
        // cite: frameworks-base Activity.java#invalidateOptionsMenu
        MethodSpec {
            name: "invalidateOptionsMenu",
            proto: "()V",
            handler: invalidate_options_menu,
        },
        // cite: frameworks-base Activity.java#getMenuInflater
        MethodSpec {
            name: "getMenuInflater",
            proto: "()Landroid/view/MenuInflater;",
            handler: get_menu_inflater,
        },
        // cite: frameworks-base Activity.java#getActionBar
        MethodSpec {
            name: "getActionBar",
            proto: "()Landroid/app/ActionBar;",
            handler: get_action_bar_shared,
        },
        MethodSpec {
            name: "getSupportActionBar",
            proto: "()Landroidx/appcompat/app/ActionBar;",
            handler: get_action_bar_shared,
        },
        // cite: frameworks-base Activity.java#setTheme
        MethodSpec {
            name: "setTheme",
            proto: "(I)V",
            handler: set_theme,
        },
        // cite: frameworks-base Activity.java#setRequestedOrientation, getRequestedOrientation
        MethodSpec {
            name: "setRequestedOrientation",
            proto: "(I)V",
            handler: set_requested_orientation,
        },
        MethodSpec {
            name: "getRequestedOrientation",
            proto: "()I",
            handler: get_requested_orientation,
        },
        // cite: frameworks-base Activity.java#setVolumeControlStream, getVolumeControlStream
        MethodSpec {
            name: "setVolumeControlStream",
            proto: "(I)V",
            handler: set_volume_control_stream,
        },
        MethodSpec {
            name: "getVolumeControlStream",
            proto: "()I",
            handler: get_volume_control_stream,
        },
        // cite: frameworks-base Activity.java#setShowWhenLocked, setTurnScreenOn
        MethodSpec {
            name: "setShowWhenLocked",
            proto: "(Z)V",
            handler: set_window_bool,
        },
        MethodSpec {
            name: "setTurnScreenOn",
            proto: "(Z)V",
            handler: set_window_bool,
        },
        // cite: frameworks-base Activity.java#registerActivityLifecycleCallbacks
        MethodSpec {
            name: "registerActivityLifecycleCallbacks",
            proto: "(Landroid/app/Application$ActivityLifecycleCallbacks;)V",
            handler: register_lifecycle_callbacks,
        },
        // cite: frameworks-base Activity.java#getFragmentManager
        MethodSpec {
            name: "getFragmentManager",
            proto: "()Landroid/app/FragmentManager;",
            handler: get_fragment_manager,
        },
        // cite: frameworks-base Activity.java#getWindow
        MethodSpec {
            name: "getWindow",
            proto: "()Landroid/view/Window;",
            handler: get_window,
        },
        // cite: frameworks-base Activity.java#getWindowManager
        MethodSpec {
            name: "getWindowManager",
            proto: "()Landroid/view/WindowManager;",
            handler: get_window_manager,
        },
        // cite: frameworks-base Activity.java#runOnUiThread
        MethodSpec {
            name: "runOnUiThread",
            proto: "(Ljava/lang/Runnable;)V",
            handler: run_on_ui_thread,
        },
        // cite: frameworks-base Activity.java#setContentView
        MethodSpec {
            name: "setContentView",
            proto: "(Landroid/view/View;)V",
            handler: set_content_view,
        },
        MethodSpec {
            name: "setContentView",
            proto: "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            handler: set_content_view,
        },
        MethodSpec {
            name: "setContentView",
            proto: "(I)V",
            handler: set_content_view_res_id,
        },
        // cite: frameworks-base Activity.java#findViewById
        MethodSpec {
            name: "findViewById",
            proto: "(I)Landroid/view/View;",
            handler: find_view_by_id,
        },
        // cite: frameworks-base Activity.java#getLayoutInflater
        MethodSpec {
            name: "getLayoutInflater",
            proto: "()Landroid/view/LayoutInflater;",
            handler: get_layout_inflater,
        },
        // cite: frameworks-base Activity.java#getIntent
        MethodSpec {
            name: "getIntent",
            proto: "()Landroid/content/Intent;",
            handler: get_intent,
        },
        // cite: frameworks-base Activity.java#getApplication
        MethodSpec {
            name: "getApplication",
            proto: "()Landroid/app/Application;",
            handler: get_application,
        },
        // cite: frameworks-base Activity.java#getComponentName
        MethodSpec {
            name: "getComponentName",
            proto: "()Landroid/content/ComponentName;",
            handler: get_component_name,
        },
        // cite: frameworks-base Activity.java#getLocalClassName
        MethodSpec {
            name: "getLocalClassName",
            proto: "()Ljava/lang/String;",
            handler: get_local_class_name,
        },
        // cite: frameworks-base Activity.java#getPreferences
        MethodSpec {
            name: "getPreferences",
            proto: "(I)Landroid/content/SharedPreferences;",
            handler: get_preferences,
        },
        // cite: frameworks-base Activity.java#getOnBackInvokedDispatcher
        MethodSpec {
            name: "getOnBackInvokedDispatcher",
            proto: "()Landroid/window/OnBackInvokedDispatcher;",
            handler: get_on_back_invoked_dispatcher,
        },
        // cite: frameworks-base Activity.java#getResources
        MethodSpec {
            name: "getResources",
            proto: "()Landroid/content/res/Resources;",
            handler: get_resources,
        },
        // cite: frameworks-base Activity.java#getTitle
        MethodSpec {
            name: "getTitle",
            proto: "()Ljava/lang/CharSequence;",
            handler: get_title,
        },
        // cite: frameworks-base Activity.java#getLastNonConfigurationInstance
        MethodSpec {
            name: "getLastNonConfigurationInstance",
            proto: "()Ljava/lang/Object;",
            handler: return_null,
        },
        // cite: frameworks-base Activity.java#isFinishing
        MethodSpec {
            name: "isFinishing",
            proto: "()Z",
            handler: return_zero,
        },
        // cite: frameworks-base Activity.java#onActivityResult
        MethodSpec {
            name: "onActivityResult",
            proto: "(IILandroid/content/Intent;)V",
            handler: noop_void,
        },
        // cite: frameworks-base Activity.java#onBackPressed, onNavigateUp
        MethodSpec {
            name: "onBackPressed",
            proto: "()V",
            handler: activity_on_back_pressed,
        },
        MethodSpec {
            name: "onNavigateUp",
            proto: "()Z",
            handler: activity_on_navigate_up,
        },
        // cite: frameworks-base Activity.java#onKeyDown, onKeyUp, onKeyLongPress, onKeyMultiple
        MethodSpec {
            name: "onKeyDown",
            proto: "(ILandroid/view/KeyEvent;)Z",
            handler: activity_on_key_down,
        },
        MethodSpec {
            name: "onKeyUp",
            proto: "(ILandroid/view/KeyEvent;)Z",
            handler: activity_on_key_up,
        },
        MethodSpec {
            name: "onKeyLongPress",
            proto: "(ILandroid/view/KeyEvent;)Z",
            handler: return_zero,
        },
        MethodSpec {
            name: "onKeyMultiple",
            proto: "(IILandroid/view/KeyEvent;)Z",
            handler: return_zero,
        },
    ],
}];

// cite: frameworks-base Activity.java#onCreate
fn activity_on_create(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.arg(0).cloned() {
        call.vm().dispatch_activity_fragments_state(
            &receiver,
            crate::framework::state::FragmentState::Created,
            call.depth(),
        )?;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn invalidate_options_menu(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_invalidate_options_menu(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_menu_inflater(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.alloc_object("Landroid/view/MenuInflater;"),
    )))
}

fn set_theme(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_set_theme(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_requested_orientation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_write_requested_orientation(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Activity.java#setVolumeControlStream
fn set_volume_control_stream(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_type)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let field = crate::dex::DexFieldId {
        class_descriptor: "Landroid/app/Activity;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "volumeControlStream".to_owned(),
    };
    call.write_field(receiver, &field, DexValue::Int(*stream_type));
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Activity.java#getVolumeControlStream
fn get_volume_control_stream(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let field = crate::dex::DexFieldId {
        class_descriptor: "Landroid/app/Activity;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "volumeControlStream".to_owned(),
    };
    let stream_type = match call.read_field(receiver, &field) {
        Some(DexValue::Int(v)) => v,
        _ => i32::MIN,
    };
    Ok(Some(DexExecutionResult::Int(stream_type)))
}

fn get_requested_orientation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_read_requested_orientation(invocation)
        .map(DexExecutionResult::Int))
}

fn set_window_bool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_write_window_bool(invocation, call.method().name.as_str())
        .map(|()| DexExecutionResult::Void))
}

fn register_lifecycle_callbacks(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .register_activity_lifecycle_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Activity.java#getFragmentManager
fn get_fragment_manager(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.arg(0).cloned() {
        let manager = call.vm().activity_fragment_manager(&receiver, false);
        return Ok(Some(DexExecutionResult::Value(manager)));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/app/FragmentManager;"),
    ))))
}

fn get_window(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_window(invocation)
        .map(DexExecutionResult::Value))
}

// cite: frameworks-base Activity.java#getWindowManager
fn get_window_manager(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/WindowManagerImpl;:window"),
    ))))
}

fn run_on_ui_thread(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm()
        .activity_run_on_ui_thread(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn set_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_set_content_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_content_view_res_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm()
        .record_content_view_argument_at_depth(invocation, 1, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn find_view_by_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_find_view_by_id(invocation)
        .map(DexExecutionResult::Value))
}

fn get_layout_inflater(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/LayoutInflater;.bootstrap"),
    ))))
}

fn get_intent(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/Intent;.bootstrap"),
    ))))
}

fn get_application(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().application_value(),
    )))
}

fn get_component_name(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/ComponentName;.bootstrap"),
    ))))
}

fn activity_local_class_name(call: &FrameworkCall<'_>, receiver: &DexValue) -> String {
    let class_name = call
        .value_class_descriptor(receiver)
        .and_then(|d| d.strip_prefix('L'))
        .and_then(|d| d.strip_suffix(';'))
        .map(|d| d.replace('/', "."))
        .unwrap_or_else(|| "Activity".to_owned());
    if let Some(pkg) = call.vm().package_name() {
        let prefix = format!("{pkg}.");
        if let Some(local) = class_name.strip_prefix(&prefix) {
            return local.to_owned();
        }
    }
    class_name
}

// cite: frameworks-base Activity.java#getLocalClassName
fn get_local_class_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let name = activity_local_class_name(call, receiver);
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

// cite: frameworks-base Activity.java#getPreferences
fn get_preferences(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, _mode]) = call.args() else {
        return Ok(None);
    };
    let name = activity_local_class_name(call, receiver);
    Ok(call
        .vm()
        .shared_preferences_reference_for_context(receiver, &name)
        .map(DexExecutionResult::Value))
}

fn get_on_back_invoked_dispatcher(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.args().and_then(|a| a.first()) {
        if call.value_is_object_like(receiver) {
            let key = crate::framework::helpers::map_identity_key(receiver);
            if let Some(window_key) = call
                .vm()
                .framework()
                .window
                .borrow()
                .window_key_for_activity(&key)
            {
                return Ok(Some(DexExecutionResult::Value(
                    crate::framework::android::window::window_back_dispatcher_ref(&window_key),
                )));
            }
        }
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/window/OnBackInvokedDispatcher;.bootstrap"),
    ))))
}

fn activity_on_back_pressed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let _ = crate::input_dispatcher::default_activity_on_back_pressed(call.vm(), call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn activity_on_navigate_up(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let handled =
        crate::input_dispatcher::default_activity_on_back_pressed(call.vm(), call.depth())?;
    Ok(Some(DexExecutionResult::Int(handled)))
}

// cite: frameworks-base Activity.java#onKeyDown
fn activity_on_key_down(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    use crate::framework::android::view::key_event::{
        update_key_event_data, FLAG_START_TRACKING, KEYCODE_BACK,
    };
    let key_code = match call.arg(1) {
        Some(DexValue::Int(code)) => *code,
        _ => return Ok(Some(DexExecutionResult::Int(0))),
    };
    if key_code == KEYCODE_BACK {
        if let Some(event) = call.arg(2).cloned() {
            let _ = update_key_event_data(call.vm(), &event, |d| {
                d.flags |= FLAG_START_TRACKING;
            });
        }
        return Ok(Some(DexExecutionResult::Int(1)));
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

// cite: frameworks-base Activity.java#onKeyUp
fn activity_on_key_up(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    use crate::framework::android::view::key_event::{
        read_key_event_data, FLAG_CANCELED, FLAG_TRACKING, KEYCODE_BACK,
    };
    let key_code = match call.arg(1) {
        Some(DexValue::Int(code)) => *code,
        _ => return Ok(Some(DexExecutionResult::Int(0))),
    };
    if key_code == KEYCODE_BACK {
        let tracked = call
            .arg(2)
            .and_then(|event| read_key_event_data(call.vm(), event))
            .is_some_and(|d| (d.flags & FLAG_TRACKING) != 0 && (d.flags & FLAG_CANCELED) == 0);
        if tracked {
            let receiver = call.arg(0).cloned();
            if let Some(activity) = receiver {
                if let Some(desc) = call.value_class_descriptor(&activity).map(str::to_owned) {
                    let method = crate::dex::DexMethodId {
                        class_descriptor: desc.clone(),
                        name: "onBackPressed".to_owned(),
                        proto: crate::dex::DexProto {
                            shorty: "V".to_owned(),
                            return_type: "V".to_owned(),
                            parameters: Vec::new(),
                        },
                    };
                    if let Some(resolved) = call
                        .vm()
                        .resolve_exact_method_in_class_hierarchy(&desc, &method)?
                    {
                        let depth = call.depth();
                        let _ = call.vm().execute_method(
                            None,
                            &resolved,
                            Some(&[activity]),
                            depth + 1,
                        )?;
                        return Ok(Some(DexExecutionResult::Int(1)));
                    }
                }
            }
            let _ =
                crate::input_dispatcher::default_activity_on_back_pressed(call.vm(), call.depth())?;
            return Ok(Some(DexExecutionResult::Int(1)));
        }
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

fn get_resources(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/res/Resources;.bootstrap"),
    ))))
}

fn get_title(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let class_descriptor = call
        .arg(0)
        .and_then(|value| call.value_class_descriptor(value));
    let title = match class_descriptor {
        Some(class_descriptor) => match call.vm().resolve_activity_title(class_descriptor) {
            Ok(title) => title.unwrap_or_default(),
            Err(error) => {
                return Ok(Some(DexExecutionResult::Throw(
                    call.vm().resource_not_found_exception(error),
                )));
            }
        },
        None => String::new(),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        title,
    )))))
}
