use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::helpers::{
    dex_value_is_object_like, map_identity_key, value_class_descriptor,
};
use crate::framework::state::ScaleGestureDetectorData;
use crate::framework::vm::FrameworkVm;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};
use crate::input_dispatcher::{
    read_motion_event_data, ACTION_CANCEL, ACTION_MASK, ACTION_MOVE, ACTION_POINTER_DOWN,
    ACTION_POINTER_INDEX_MASK, ACTION_POINTER_INDEX_SHIFT, ACTION_POINTER_UP, ACTION_UP,
};

// cite: frameworks-base ScaleGestureDetector.java#ScaleGestureDetector, OnScaleGestureListener, SimpleOnScaleGestureListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/ScaleGestureDetector;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ScaleGestureDetector.java#ScaleGestureDetector
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/ScaleGestureDetector$OnScaleGestureListener;)V",
                handler: init_scale_detector,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/ScaleGestureDetector$OnScaleGestureListener;Landroid/os/Handler;)V",
                handler: init_scale_detector,
            },
            // cite: frameworks-base ScaleGestureDetector.java#onTouchEvent
            MethodSpec {
                name: "onTouchEvent",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: on_touch_event,
            },
            // cite: frameworks-base ScaleGestureDetector.java#isInProgress, getFocusX, getFocusY, getCurrentSpan, getCurrentSpanX, getCurrentSpanY, getPreviousSpan, getPreviousSpanX, getPreviousSpanY, getScaleFactor, getTimeDelta, getEventTime, setQuickScaleEnabled, isQuickScaleEnabled
            MethodSpec {
                name: "isInProgress",
                proto: "()Z",
                handler: is_in_progress,
            },
            MethodSpec {
                name: "getFocusX",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getFocusY",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getCurrentSpan",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getCurrentSpanX",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getCurrentSpanY",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getPreviousSpan",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getPreviousSpanX",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getPreviousSpanY",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getScaleFactor",
                proto: "()F",
                handler: get_float_metric,
            },
            MethodSpec {
                name: "getTimeDelta",
                proto: "()J",
                handler: get_time_delta,
            },
            MethodSpec {
                name: "getEventTime",
                proto: "()J",
                handler: get_event_time,
            },
            MethodSpec {
                name: "setQuickScaleEnabled",
                proto: "(Z)V",
                handler: set_quick_scale_enabled,
            },
            MethodSpec {
                name: "isQuickScaleEnabled",
                proto: "()Z",
                handler: is_quick_scale_enabled,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/ScaleGestureDetector$OnScaleGestureListener;",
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
        descriptor: "Landroid/view/ScaleGestureDetector$SimpleOnScaleGestureListener;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/ScaleGestureDetector$OnScaleGestureListener;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onScale",
                proto: "(Landroid/view/ScaleGestureDetector;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onScaleBegin",
                proto: "(Landroid/view/ScaleGestureDetector;)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "onScaleEnd",
                proto: "(Landroid/view/ScaleGestureDetector;)V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn init_scale_detector(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() < 3 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = map_identity_key(&args[0]);
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .scale_gesture_detectors
        .insert(
            key,
            ScaleGestureDetectorData {
                listener: args[2].clone(),
                in_progress: false,
                quick_scale_enabled: true,
                focus_x: 0.0,
                focus_y: 0.0,
                curr_span: 0.0,
                prev_span: 0.0,
                curr_span_x: 0.0,
                curr_span_y: 0.0,
                prev_span_x: 0.0,
                prev_span_y: 0.0,
                curr_time: 0,
                prev_time: 0,
            },
        );
    Ok(Some(DexExecutionResult::Void))
}

fn invoke_scale_bool(
    vm: &dyn FrameworkVm,
    listener: &DexValue,
    detector: &DexValue,
    name: &str,
    depth: usize,
) -> Result<bool> {
    if !dex_value_is_object_like(listener) {
        return Ok(false);
    }
    let Some(desc) = value_class_descriptor(listener) else {
        return Ok(false);
    };
    let method = DexMethodId {
        class_descriptor: desc.to_owned(),
        name: name.to_owned(),
        proto: DexProto {
            shorty: "ZL".to_owned(),
            return_type: "Z".to_owned(),
            parameters: vec!["Landroid/view/ScaleGestureDetector;".to_owned()],
        },
    };
    let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? else {
        if name == "onScaleBegin"
            && vm.descriptor_matches_type(
                desc,
                "Landroid/view/ScaleGestureDetector$SimpleOnScaleGestureListener;",
            )
        {
            return Ok(true);
        }
        return Ok(false);
    };
    match vm.execute_method(
        None,
        &resolved,
        Some(&[listener.clone(), detector.clone()]),
        depth + 1,
    )? {
        DexExecutionResult::Int(v) => Ok(v != 0),
        _ => Ok(false),
    }
}

fn invoke_scale_void(
    vm: &dyn FrameworkVm,
    listener: &DexValue,
    detector: &DexValue,
    name: &str,
    depth: usize,
) -> Result<()> {
    if !dex_value_is_object_like(listener) {
        return Ok(());
    }
    let Some(desc) = value_class_descriptor(listener) else {
        return Ok(());
    };
    let method = DexMethodId {
        class_descriptor: desc.to_owned(),
        name: name.to_owned(),
        proto: DexProto {
            shorty: "VL".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec!["Landroid/view/ScaleGestureDetector;".to_owned()],
        },
    };
    if let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? {
        let _ = vm.execute_method(
            None,
            &resolved,
            Some(&[listener.clone(), detector.clone()]),
            depth + 1,
        )?;
    }
    Ok(())
}

// cite: frameworks-base ScaleGestureDetector.java#onTouchEvent
fn on_touch_event(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Int(1)));
    }
    let detector = args[0].clone();
    let key = map_identity_key(&detector);
    let Some(data) = read_motion_event_data(call.vm(), &args[1]) else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    let Some(mut state) = call
        .vm()
        .framework()
        .input
        .borrow()
        .scale_gesture_detectors
        .get(&key)
        .cloned()
    else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };

    let action_masked = data.action & ACTION_MASK;
    let action_index =
        ((data.action & ACTION_POINTER_INDEX_MASK) >> ACTION_POINTER_INDEX_SHIFT) as usize;
    let skip_index = if action_masked == ACTION_POINTER_UP {
        Some(action_index)
    } else {
        None
    };

    let mut sum_x = 0.0f32;
    let mut sum_y = 0.0f32;
    let mut active_count = 0usize;
    for (idx, p) in data.pointers.iter().enumerate() {
        if skip_index == Some(idx) {
            continue;
        }
        sum_x += p.x + data.x_offset;
        sum_y += p.y + data.y_offset;
        active_count += 1;
    }

    let vm = call.vm();
    let depth = call.depth();

    if action_masked == ACTION_UP || action_masked == ACTION_CANCEL || active_count < 2 {
        if state.in_progress {
            state.in_progress = false;
            vm.framework()
                .input
                .borrow_mut()
                .scale_gesture_detectors
                .insert(key.clone(), state.clone());
            invoke_scale_void(vm, &state.listener, &detector, "onScaleEnd", depth)?;
        } else {
            vm.framework()
                .input
                .borrow_mut()
                .scale_gesture_detectors
                .insert(key, state);
        }
        return Ok(Some(DexExecutionResult::Int(1)));
    }

    let focus_x = sum_x / active_count as f32;
    let focus_y = sum_y / active_count as f32;
    let mut dev_sum_x = 0.0f32;
    let mut dev_sum_y = 0.0f32;
    for (idx, p) in data.pointers.iter().enumerate() {
        if skip_index == Some(idx) {
            continue;
        }
        dev_sum_x += ((p.x + data.x_offset) - focus_x).abs();
        dev_sum_y += ((p.y + data.y_offset) - focus_y).abs();
    }
    let span_x = (dev_sum_x / active_count as f32) * 2.0;
    let span_y = (dev_sum_y / active_count as f32) * 2.0;
    let span = span_x.hypot(span_y);

    state.focus_x = focus_x;
    state.focus_y = focus_y;
    state.curr_time = data.event_time;

    if !state.in_progress && (action_masked == ACTION_POINTER_DOWN || action_masked == ACTION_MOVE)
    {
        state.prev_span = span;
        state.curr_span = span;
        state.prev_span_x = span_x;
        state.curr_span_x = span_x;
        state.prev_span_y = span_y;
        state.curr_span_y = span_y;
        state.prev_time = data.event_time;
        vm.framework()
            .input
            .borrow_mut()
            .scale_gesture_detectors
            .insert(key.clone(), state.clone());
        let accepted = invoke_scale_bool(vm, &state.listener, &detector, "onScaleBegin", depth)?;
        state.in_progress = accepted;
        vm.framework()
            .input
            .borrow_mut()
            .scale_gesture_detectors
            .insert(key, state);
        return Ok(Some(DexExecutionResult::Int(1)));
    }

    if state.in_progress && action_masked == ACTION_MOVE {
        state.curr_span = span;
        state.curr_span_x = span_x;
        state.curr_span_y = span_y;
        vm.framework()
            .input
            .borrow_mut()
            .scale_gesture_detectors
            .insert(key.clone(), state.clone());
        let accepted = invoke_scale_bool(vm, &state.listener, &detector, "onScale", depth)?;
        if accepted {
            state.prev_span = state.curr_span;
            state.prev_span_x = state.curr_span_x;
            state.prev_span_y = state.curr_span_y;
            state.prev_time = state.curr_time;
            vm.framework()
                .input
                .borrow_mut()
                .scale_gesture_detectors
                .insert(key, state);
        }
    }

    Ok(Some(DexExecutionResult::Int(1)))
}

fn is_in_progress(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(receiver);
    let in_progress = call
        .vm()
        .framework()
        .input
        .borrow()
        .scale_gesture_detectors
        .get(&key)
        .map(|s| s.in_progress)
        .unwrap_or(false);
    Ok(Some(DexExecutionResult::Int(i32::from(in_progress))))
}

fn get_float_metric(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Float(0.0))));
    };
    let key = map_identity_key(receiver);
    let input = call.vm().framework().input.borrow();
    let value = match input.scale_gesture_detectors.get(&key) {
        Some(s) => match call.method().name.as_str() {
            "getFocusX" => s.focus_x,
            "getFocusY" => s.focus_y,
            "getCurrentSpan" => s.curr_span,
            "getCurrentSpanX" => s.curr_span_x,
            "getCurrentSpanY" => s.curr_span_y,
            "getPreviousSpan" => s.prev_span,
            "getPreviousSpanX" => s.prev_span_x,
            "getPreviousSpanY" => s.prev_span_y,
            "getScaleFactor" => {
                if s.prev_span > 0.0 {
                    s.curr_span / s.prev_span
                } else {
                    1.0
                }
            }
            _ => 0.0,
        },
        None => {
            if call.method().name == "getScaleFactor" {
                1.0
            } else {
                0.0
            }
        }
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_time_delta(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Long(0))));
    };
    let key = map_identity_key(receiver);
    let delta = call
        .vm()
        .framework()
        .input
        .borrow()
        .scale_gesture_detectors
        .get(&key)
        .map(|s| s.curr_time.saturating_sub(s.prev_time))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Value(DexValue::Long(delta))))
}

fn get_event_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Long(0))));
    };
    let key = map_identity_key(receiver);
    let time = call
        .vm()
        .framework()
        .input
        .borrow()
        .scale_gesture_detectors
        .get(&key)
        .map(|s| s.curr_time)
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Value(DexValue::Long(time))))
}

fn set_quick_scale_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let DexValue::Int(enabled) = args[1] else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(&args[0]);
    if let Some(s) = call
        .vm()
        .framework()
        .input
        .borrow_mut()
        .scale_gesture_detectors
        .get_mut(&key)
    {
        s.quick_scale_enabled = enabled != 0;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn is_quick_scale_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    let key = map_identity_key(receiver);
    let enabled = call
        .vm()
        .framework()
        .input
        .borrow()
        .scale_gesture_detectors
        .get(&key)
        .map(|s| s.quick_scale_enabled)
        .unwrap_or(true);
    Ok(Some(DexExecutionResult::Int(i32::from(enabled))))
}
