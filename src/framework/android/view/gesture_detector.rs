use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::helpers::{
    dex_value_is_object_like, map_identity_key, value_class_descriptor,
};
use crate::framework::state::{GestureDetectorData, VelocitySample};
use crate::framework::vm::FrameworkVm;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};
use crate::input_dispatcher::{
    read_motion_event_data, ACTION_CANCEL, ACTION_DOWN, ACTION_MASK, ACTION_MOVE, ACTION_UP,
};

// cite: frameworks-base ViewConfiguration.java#TOUCH_SLOP, DOUBLE_TAP_SLOP, DOUBLE_TAP_TIMEOUT, DEFAULT_LONG_PRESS_TIMEOUT, MINIMUM_FLING_VELOCITY
const TOUCH_SLOP_PX: f32 = 8.0;
const DOUBLE_TAP_SLOP_PX: f32 = 100.0;
const DOUBLE_TAP_TIMEOUT_MS: i64 = 300;
const LONG_PRESS_TIMEOUT_MS: i64 = 500;
const MIN_FLING_VELOCITY: f32 = 50.0;

// cite: frameworks-base GestureDetector.java#GestureDetector, OnGestureListener, OnDoubleTapListener, OnContextClickListener, SimpleOnGestureListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/GestureDetector;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base GestureDetector.java#GestureDetector
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/GestureDetector$OnGestureListener;)V",
                handler: init_detector,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/GestureDetector$OnGestureListener;Landroid/os/Handler;)V",
                handler: init_detector,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;)V",
                handler: init_detector,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;Landroid/os/Handler;)V",
                handler: init_detector,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;Landroid/os/Handler;Z)V",
                handler: init_detector,
            },
            // cite: frameworks-base GestureDetector.java#setOnDoubleTapListener, setContextClickListener, setIsLongpressEnabled, isLongpressEnabled
            MethodSpec {
                name: "setOnDoubleTapListener",
                proto: "(Landroid/view/GestureDetector$OnDoubleTapListener;)V",
                handler: set_double_tap_listener,
            },
            MethodSpec {
                name: "setContextClickListener",
                proto: "(Landroid/view/GestureDetector$OnContextClickListener;)V",
                handler: set_context_click_listener,
            },
            MethodSpec {
                name: "setIsLongpressEnabled",
                proto: "(Z)V",
                handler: set_is_longpress_enabled,
            },
            MethodSpec {
                name: "isLongpressEnabled",
                proto: "()Z",
                handler: is_longpress_enabled,
            },
            // cite: frameworks-base GestureDetector.java#onTouchEvent, onGenericMotionEvent
            MethodSpec {
                name: "onTouchEvent",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: on_touch_event,
            },
            MethodSpec {
                name: "onGenericMotionEvent",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/GestureDetector$OnGestureListener;",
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
        descriptor: "Landroid/view/GestureDetector$OnDoubleTapListener;",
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
        descriptor: "Landroid/view/GestureDetector$OnContextClickListener;",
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
        descriptor: "Landroid/view/GestureDetector$SimpleOnGestureListener;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/view/GestureDetector$OnGestureListener;",
            "Landroid/view/GestureDetector$OnDoubleTapListener;",
            "Landroid/view/GestureDetector$OnContextClickListener;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base GestureDetector.java#SimpleOnGestureListener
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDown",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onShowPress",
                proto: "(Landroid/view/MotionEvent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onSingleTapUp",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onScroll",
                proto: "(Landroid/view/MotionEvent;Landroid/view/MotionEvent;FF)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onLongPress",
                proto: "(Landroid/view/MotionEvent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onFling",
                proto: "(Landroid/view/MotionEvent;Landroid/view/MotionEvent;FF)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onSingleTapConfirmed",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onDoubleTap",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onDoubleTapEvent",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "onContextClick",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: return_zero,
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

// cite: frameworks-base GestureDetector.java#GestureDetector
fn init_detector(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() < 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let proto = call.method().proto.parameters.as_slice();
    let listener_idx = if proto
        .first()
        .is_some_and(|p| p == "Landroid/content/Context;")
    {
        2
    } else {
        1
    };
    let listener = args.get(listener_idx).cloned().unwrap_or(DexValue::Null);
    let double_tap_listener = if let Some(desc) = value_class_descriptor(&listener) {
        if call
            .vm()
            .descriptor_matches_type(desc, "Landroid/view/GestureDetector$OnDoubleTapListener;")
        {
            Some(listener.clone())
        } else {
            None
        }
    } else {
        None
    };

    let key = map_identity_key(&args[0]);
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .gesture_detectors
        .insert(
            key,
            GestureDetectorData {
                listener,
                double_tap_listener,
                context_click_listener: None,
                longpress_enabled: true,
                down_x: 0.0,
                down_y: 0.0,
                last_x: 0.0,
                last_y: 0.0,
                down_time: 0,
                in_tap_region: false,
                always_in_tap_region: false,
                in_long_press: false,
                is_double_tapping: false,
                last_up_time: 0,
                last_down_x: 0.0,
                last_down_y: 0.0,
                down_event: None,
                velocity_samples: Vec::new(),
            },
        );
    Ok(Some(DexExecutionResult::Void))
}

fn set_double_tap_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = map_identity_key(&args[0]);
    if let Some(detector) = call
        .vm()
        .framework()
        .input
        .borrow_mut()
        .gesture_detectors
        .get_mut(&key)
    {
        detector.double_tap_listener = if dex_value_is_object_like(&args[1]) {
            Some(args[1].clone())
        } else {
            None
        };
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_context_click_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = map_identity_key(&args[0]);
    if let Some(detector) = call
        .vm()
        .framework()
        .input
        .borrow_mut()
        .gesture_detectors
        .get_mut(&key)
    {
        detector.context_click_listener = if dex_value_is_object_like(&args[1]) {
            Some(args[1].clone())
        } else {
            None
        };
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_is_longpress_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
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
    if let Some(detector) = call
        .vm()
        .framework()
        .input
        .borrow_mut()
        .gesture_detectors
        .get_mut(&key)
    {
        detector.longpress_enabled = enabled != 0;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn is_longpress_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    let Some(receiver) = args.first() else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    let key = map_identity_key(receiver);
    let enabled = call
        .vm()
        .framework()
        .input
        .borrow()
        .gesture_detectors
        .get(&key)
        .map(|d| d.longpress_enabled)
        .unwrap_or(true);
    Ok(Some(DexExecutionResult::Int(i32::from(enabled))))
}

fn invoke_listener_bool(
    vm: &dyn FrameworkVm,
    listener: &DexValue,
    name: &str,
    params: &[&str],
    shorty: &str,
    args: &[DexValue],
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
            shorty: shorty.to_owned(),
            return_type: "Z".to_owned(),
            parameters: params.iter().map(|s| (*s).to_owned()).collect(),
        },
    };
    let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? else {
        return Ok(false);
    };
    let mut full_args = Vec::with_capacity(args.len() + 1);
    full_args.push(listener.clone());
    full_args.extend_from_slice(args);
    match vm.execute_method(None, &resolved, Some(&full_args), depth + 1)? {
        DexExecutionResult::Int(v) => Ok(v != 0),
        _ => Ok(false),
    }
}

fn invoke_listener_void(
    vm: &dyn FrameworkVm,
    listener: &DexValue,
    name: &str,
    params: &[&str],
    shorty: &str,
    args: &[DexValue],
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
            shorty: shorty.to_owned(),
            return_type: "V".to_owned(),
            parameters: params.iter().map(|s| (*s).to_owned()).collect(),
        },
    };
    if let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? {
        let mut full_args = Vec::with_capacity(args.len() + 1);
        full_args.push(listener.clone());
        full_args.extend_from_slice(args);
        let _ = vm.execute_method(None, &resolved, Some(&full_args), depth + 1)?;
    }
    Ok(())
}

fn compute_fling_velocity(samples: &[VelocitySample]) -> (f32, f32) {
    if samples.len() < 2 {
        return (0.0, 0.0);
    }
    let newest = samples.last().unwrap();
    let cutoff = newest.time_ms.saturating_sub(100);
    let oldest = samples
        .iter()
        .find(|s| s.time_ms >= cutoff)
        .unwrap_or(&samples[0]);
    let dt_ms = (newest.time_ms - oldest.time_ms) as f32;
    if dt_ms <= 0.0 {
        return (0.0, 0.0);
    }
    (
        (newest.x - oldest.x) / dt_ms * 1000.0,
        (newest.y - oldest.y) / dt_ms * 1000.0,
    )
}

// cite: frameworks-base GestureDetector.java#onTouchEvent
fn on_touch_event(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let key = map_identity_key(&args[0]);
    let event = args[1].clone();
    let Some(data) = read_motion_event_data(call.vm(), &event) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let Some(primary) = data.pointers.first() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let x = primary.x + data.x_offset;
    let y = primary.y + data.y_offset;
    let action_masked = data.action & ACTION_MASK;

    let Some(mut state) = call
        .vm()
        .framework()
        .input
        .borrow()
        .gesture_detectors
        .get(&key)
        .cloned()
    else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };

    let depth = call.depth();
    let vm = call.vm();
    let mut handled = false;

    match action_masked {
        ACTION_DOWN => {
            let is_double_tap = state.double_tap_listener.is_some()
                && state.last_up_time > 0
                && (data.event_time - state.last_up_time) <= DOUBLE_TAP_TIMEOUT_MS
                && ((x - state.last_down_x).hypot(y - state.last_down_y) <= DOUBLE_TAP_SLOP_PX);
            state.is_double_tapping = is_double_tap;
            state.down_x = x;
            state.down_y = y;
            state.last_x = x;
            state.last_y = y;
            state.down_time = data.event_time;
            state.in_tap_region = true;
            state.always_in_tap_region = true;
            state.in_long_press = false;
            state.down_event = Some(event.clone());
            state.velocity_samples.clear();
            state.velocity_samples.push(VelocitySample {
                time_ms: data.event_time,
                x,
                y,
            });

            if is_double_tap {
                if let Some(dtl) = state.double_tap_listener.clone() {
                    handled |= invoke_listener_bool(
                        vm,
                        &dtl,
                        "onDoubleTap",
                        &["Landroid/view/MotionEvent;"],
                        "ZL",
                        std::slice::from_ref(&event),
                        depth,
                    )?;
                    handled |= invoke_listener_bool(
                        vm,
                        &dtl,
                        "onDoubleTapEvent",
                        &["Landroid/view/MotionEvent;"],
                        "ZL",
                        std::slice::from_ref(&event),
                        depth,
                    )?;
                }
            }
            handled |= invoke_listener_bool(
                vm,
                &state.listener,
                "onDown",
                &["Landroid/view/MotionEvent;"],
                "ZL",
                std::slice::from_ref(&event),
                depth,
            )?;
        }
        ACTION_MOVE => {
            state.velocity_samples.push(VelocitySample {
                time_ms: data.event_time,
                x,
                y,
            });
            if state.velocity_samples.len() > 20 {
                state.velocity_samples.remove(0);
            }
            let scroll_x = state.last_x - x;
            let scroll_y = state.last_y - y;
            if state.is_double_tapping {
                if let Some(dtl) = state.double_tap_listener.clone() {
                    handled |= invoke_listener_bool(
                        vm,
                        &dtl,
                        "onDoubleTapEvent",
                        &["Landroid/view/MotionEvent;"],
                        "ZL",
                        std::slice::from_ref(&event),
                        depth,
                    )?;
                }
            } else if state.always_in_tap_region {
                let dx = x - state.down_x;
                let dy = y - state.down_y;
                if dx * dx + dy * dy > TOUCH_SLOP_PX * TOUCH_SLOP_PX {
                    let down_ev = state.down_event.clone().unwrap_or_else(|| event.clone());
                    handled = invoke_listener_bool(
                        vm,
                        &state.listener,
                        "onScroll",
                        &[
                            "Landroid/view/MotionEvent;",
                            "Landroid/view/MotionEvent;",
                            "F",
                            "F",
                        ],
                        "ZLLFF",
                        &[
                            down_ev,
                            event.clone(),
                            DexValue::Float(scroll_x),
                            DexValue::Float(scroll_y),
                        ],
                        depth,
                    )?;
                    state.last_x = x;
                    state.last_y = y;
                    state.always_in_tap_region = false;
                    state.in_tap_region = false;
                } else if state.longpress_enabled
                    && !state.in_long_press
                    && (data.event_time - state.down_time) >= LONG_PRESS_TIMEOUT_MS
                {
                    state.in_long_press = true;
                    invoke_listener_void(
                        vm,
                        &state.listener,
                        "onLongPress",
                        &["Landroid/view/MotionEvent;"],
                        "VL",
                        std::slice::from_ref(&event),
                        depth,
                    )?;
                }
            } else if scroll_x.abs() >= 1.0 || scroll_y.abs() >= 1.0 {
                let down_ev = state.down_event.clone().unwrap_or_else(|| event.clone());
                handled = invoke_listener_bool(
                    vm,
                    &state.listener,
                    "onScroll",
                    &[
                        "Landroid/view/MotionEvent;",
                        "Landroid/view/MotionEvent;",
                        "F",
                        "F",
                    ],
                    "ZLLFF",
                    &[
                        down_ev,
                        event.clone(),
                        DexValue::Float(scroll_x),
                        DexValue::Float(scroll_y),
                    ],
                    depth,
                )?;
                state.last_x = x;
                state.last_y = y;
            }
        }
        ACTION_UP => {
            state.velocity_samples.push(VelocitySample {
                time_ms: data.event_time,
                x,
                y,
            });
            if state.is_double_tapping {
                if let Some(dtl) = state.double_tap_listener.clone() {
                    handled |= invoke_listener_bool(
                        vm,
                        &dtl,
                        "onDoubleTapEvent",
                        &["Landroid/view/MotionEvent;"],
                        "ZL",
                        std::slice::from_ref(&event),
                        depth,
                    )?;
                }
                state.is_double_tapping = false;
            } else if state.in_long_press {
                state.in_long_press = false;
            } else if state.always_in_tap_region
                && state.longpress_enabled
                && (data.event_time - state.down_time) >= LONG_PRESS_TIMEOUT_MS
            {
                invoke_listener_void(
                    vm,
                    &state.listener,
                    "onLongPress",
                    &["Landroid/view/MotionEvent;"],
                    "VL",
                    std::slice::from_ref(&event),
                    depth,
                )?;
            } else if state.always_in_tap_region {
                handled = invoke_listener_bool(
                    vm,
                    &state.listener,
                    "onSingleTapUp",
                    &["Landroid/view/MotionEvent;"],
                    "ZL",
                    std::slice::from_ref(&event),
                    depth,
                )?;
                if let Some(dtl) = state.double_tap_listener.clone() {
                    let _ = invoke_listener_bool(
                        vm,
                        &dtl,
                        "onSingleTapConfirmed",
                        &["Landroid/view/MotionEvent;"],
                        "ZL",
                        std::slice::from_ref(&event),
                        depth,
                    )?;
                }
            } else {
                let (vx, vy) = compute_fling_velocity(&state.velocity_samples);
                if vx.abs() > MIN_FLING_VELOCITY || vy.abs() > MIN_FLING_VELOCITY {
                    let down_ev = state.down_event.clone().unwrap_or_else(|| event.clone());
                    handled = invoke_listener_bool(
                        vm,
                        &state.listener,
                        "onFling",
                        &[
                            "Landroid/view/MotionEvent;",
                            "Landroid/view/MotionEvent;",
                            "F",
                            "F",
                        ],
                        "ZLLFF",
                        &[
                            down_ev,
                            event.clone(),
                            DexValue::Float(vx),
                            DexValue::Float(vy),
                        ],
                        depth,
                    )?;
                }
            }
            state.last_up_time = data.event_time;
            state.last_down_x = state.down_x;
            state.last_down_y = state.down_y;
            state.in_tap_region = false;
            state.always_in_tap_region = false;
        }
        ACTION_CANCEL => {
            state.in_tap_region = false;
            state.always_in_tap_region = false;
            state.in_long_press = false;
            state.is_double_tapping = false;
            state.velocity_samples.clear();
        }
        _ => {}
    }

    vm.framework()
        .input
        .borrow_mut()
        .gesture_detectors
        .insert(key, state);
    Ok(Some(DexExecutionResult::Int(i32::from(handled))))
}
