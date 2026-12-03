use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::helpers::map_identity_key;
use crate::framework::state::{ScrollerData, ScrollerMode};
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base Scroller.java#DEFAULT_DURATION
const DEFAULT_SCROLL_DURATION_MS: i64 = 250;
// cite: frameworks-base ViewConfiguration.java#SCROLL_FRICTION
const DEFAULT_FRICTION: f32 = 0.015;

// cite: frameworks-base Scroller.java#Scroller
// cite: frameworks-base OverScroller.java#OverScroller
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Scroller;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Scroller.java#Scroller
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: init_scroller,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/animation/Interpolator;)V",
                handler: init_scroller,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/animation/Interpolator;Z)V",
                handler: init_scroller,
            },
            // cite: frameworks-base Scroller.java#setFriction, isFinished, forceFinished, getDuration, getCurrX, getCurrY, getCurrVelocity, getStartX, getStartY, getFinalX, getFinalY, setFinalX, setFinalY, computeScrollOffset, startScroll, fling, abortAnimation, extendDuration, timePassed
            MethodSpec {
                name: "setFriction",
                proto: "(F)V",
                handler: set_friction,
            },
            MethodSpec {
                name: "isFinished",
                proto: "()Z",
                handler: is_finished,
            },
            MethodSpec {
                name: "forceFinished",
                proto: "(Z)V",
                handler: force_finished,
            },
            MethodSpec {
                name: "getDuration",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getCurrX",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getCurrY",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getCurrVelocity",
                proto: "()F",
                handler: get_curr_velocity,
            },
            MethodSpec {
                name: "getStartX",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getStartY",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getFinalX",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getFinalY",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "setFinalX",
                proto: "(I)V",
                handler: set_final_x,
            },
            MethodSpec {
                name: "setFinalY",
                proto: "(I)V",
                handler: set_final_y,
            },
            MethodSpec {
                name: "computeScrollOffset",
                proto: "()Z",
                handler: compute_scroll_offset,
            },
            MethodSpec {
                name: "startScroll",
                proto: "(IIII)V",
                handler: start_scroll,
            },
            MethodSpec {
                name: "startScroll",
                proto: "(IIIII)V",
                handler: start_scroll,
            },
            MethodSpec {
                name: "fling",
                proto: "(IIIIIIII)V",
                handler: fling,
            },
            MethodSpec {
                name: "abortAnimation",
                proto: "()V",
                handler: abort_animation,
            },
            MethodSpec {
                name: "extendDuration",
                proto: "(I)V",
                handler: extend_duration,
            },
            MethodSpec {
                name: "timePassed",
                proto: "()I",
                handler: time_passed,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/OverScroller;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base OverScroller.java#OverScroller
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: init_scroller,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/animation/Interpolator;)V",
                handler: init_scroller,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/view/animation/Interpolator;Z)V",
                handler: init_scroller,
            },
            // cite: frameworks-base OverScroller.java#setFriction, isFinished, forceFinished, getCurrX, getCurrY, getCurrVelocity, getStartX, getStartY, getFinalX, getFinalY, getDuration, extendDuration, setFinalX, setFinalY, computeScrollOffset, startScroll, fling, isOverScrolled, abortAnimation, timePassed
            MethodSpec {
                name: "setFriction",
                proto: "(F)V",
                handler: set_friction,
            },
            MethodSpec {
                name: "isFinished",
                proto: "()Z",
                handler: is_finished,
            },
            MethodSpec {
                name: "forceFinished",
                proto: "(Z)V",
                handler: force_finished,
            },
            MethodSpec {
                name: "getDuration",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getCurrX",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getCurrY",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getCurrVelocity",
                proto: "()F",
                handler: get_curr_velocity,
            },
            MethodSpec {
                name: "getStartX",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getStartY",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getFinalX",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "getFinalY",
                proto: "()I",
                handler: get_int_field,
            },
            MethodSpec {
                name: "setFinalX",
                proto: "(I)V",
                handler: set_final_x,
            },
            MethodSpec {
                name: "setFinalY",
                proto: "(I)V",
                handler: set_final_y,
            },
            MethodSpec {
                name: "computeScrollOffset",
                proto: "()Z",
                handler: compute_scroll_offset,
            },
            MethodSpec {
                name: "startScroll",
                proto: "(IIII)V",
                handler: start_scroll,
            },
            MethodSpec {
                name: "startScroll",
                proto: "(IIIII)V",
                handler: start_scroll,
            },
            MethodSpec {
                name: "fling",
                proto: "(IIIIIIII)V",
                handler: fling,
            },
            MethodSpec {
                name: "fling",
                proto: "(IIIIIIIIII)V",
                handler: fling,
            },
            MethodSpec {
                name: "isOverScrolled",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "abortAnimation",
                proto: "()V",
                handler: abort_animation,
            },
            MethodSpec {
                name: "extendDuration",
                proto: "(I)V",
                handler: extend_duration,
            },
            MethodSpec {
                name: "timePassed",
                proto: "()I",
                handler: time_passed,
            },
        ],
    },
];

fn default_scroller_data() -> ScrollerData {
    ScrollerData {
        start_x: 0,
        start_y: 0,
        final_x: 0,
        final_y: 0,
        curr_x: 0,
        curr_y: 0,
        start_time: 0,
        duration: 0,
        finished: true,
        mode: ScrollerMode::Scroll,
        velocity_x: 0.0,
        velocity_y: 0.0,
        friction: DEFAULT_FRICTION,
    }
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn arg_f32(value: &DexValue) -> Option<f32> {
    match value {
        DexValue::Float(v) => Some(*v),
        DexValue::Int(bits) => Some(f32::from_bits(*bits as u32)),
        _ => None,
    }
}

fn init_scroller(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if call.value_is_object_like(receiver) {
        let key = map_identity_key(receiver);
        call.vm()
            .framework()
            .input
            .borrow_mut()
            .scrollers
            .insert(key, default_scroller_data());
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_friction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let Some(friction) = arg_f32(&args[1]) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let scroller = input
        .scrollers
        .entry(key)
        .or_insert_with(default_scroller_data);
    scroller.friction = friction.max(0.0001);
    Ok(Some(DexExecutionResult::Void))
}

fn is_finished(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    let key = map_identity_key(receiver);
    let finished = call
        .vm()
        .framework()
        .input
        .borrow()
        .scrollers
        .get(&key)
        .map(|s| s.finished)
        .unwrap_or(true);
    Ok(Some(DexExecutionResult::Int(i32::from(finished))))
}

fn force_finished(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let DexValue::Int(finished) = args[1] else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let scroller = input
        .scrollers
        .entry(key)
        .or_insert_with(default_scroller_data);
    scroller.finished = finished != 0;
    Ok(Some(DexExecutionResult::Void))
}

fn get_int_field(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(receiver);
    let input = call.vm().framework().input.borrow();
    let value = input
        .scrollers
        .get(&key)
        .map(|s| match call.method().name.as_str() {
            "getCurrX" => s.curr_x,
            "getCurrY" => s.curr_y,
            "getStartX" => s.start_x,
            "getStartY" => s.start_y,
            "getFinalX" => s.final_x,
            "getFinalY" => s.final_y,
            "getDuration" => s.duration as i32,
            _ => 0,
        })
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn get_curr_velocity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Float(0.0))));
    };
    let key = map_identity_key(receiver);
    let velocity = call
        .vm()
        .framework()
        .input
        .borrow()
        .scrollers
        .get(&key)
        .map(|s| {
            if s.finished {
                0.0
            } else {
                s.velocity_x.hypot(s.velocity_y)
            }
        })
        .unwrap_or(0.0);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(velocity))))
}

fn set_final_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let DexValue::Int(new_x) = args[1] else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let scroller = input
        .scrollers
        .entry(key)
        .or_insert_with(default_scroller_data);
    scroller.final_x = new_x;
    scroller.finished = false;
    Ok(Some(DexExecutionResult::Void))
}

fn set_final_y(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let DexValue::Int(new_y) = args[1] else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let scroller = input
        .scrollers
        .entry(key)
        .or_insert_with(default_scroller_data);
    scroller.final_y = new_y;
    scroller.finished = false;
    Ok(Some(DexExecutionResult::Void))
}

fn start_scroll(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() < 5 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let (DexValue::Int(start_x), DexValue::Int(start_y), DexValue::Int(dx), DexValue::Int(dy)) =
        (&args[1], &args[2], &args[3], &args[4])
    else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let duration = match args.get(5) {
        Some(DexValue::Int(d)) => i64::from((*d).max(0)),
        _ => DEFAULT_SCROLL_DURATION_MS,
    };
    let now = call.vm().main_thread_uptime_millis();
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let scroller = input
        .scrollers
        .entry(key)
        .or_insert_with(default_scroller_data);
    scroller.mode = ScrollerMode::Scroll;
    scroller.start_x = *start_x;
    scroller.start_y = *start_y;
    scroller.curr_x = *start_x;
    scroller.curr_y = *start_y;
    scroller.final_x = start_x.saturating_add(*dx);
    scroller.final_y = start_y.saturating_add(*dy);
    scroller.start_time = now;
    scroller.duration = duration;
    scroller.finished = duration == 0;
    if duration == 0 {
        scroller.curr_x = scroller.final_x;
        scroller.curr_y = scroller.final_y;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn fling(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() < 9 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let (
        DexValue::Int(start_x),
        DexValue::Int(start_y),
        DexValue::Int(vx),
        DexValue::Int(vy),
        DexValue::Int(min_x),
        DexValue::Int(max_x),
        DexValue::Int(min_y),
        DexValue::Int(max_y),
    ) = (
        &args[1], &args[2], &args[3], &args[4], &args[5], &args[6], &args[7], &args[8],
    )
    else {
        return Ok(Some(DexExecutionResult::Void));
    };

    let now = call.vm().main_thread_uptime_millis();
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let scroller = input
        .scrollers
        .entry(key)
        .or_insert_with(default_scroller_data);

    let speed = (*vx as f32).hypot(*vy as f32);
    let decel = (scroller.friction * 160000.0).max(1000.0);
    let duration_sec = speed / decel;
    let duration_ms = (duration_sec * 1000.0).round().clamp(0.0, 4000.0) as i64;
    let dist_x = (*vx as f32 * duration_sec * 0.5).round() as i32;
    let dist_y = (*vy as f32 * duration_sec * 0.5).round() as i32;

    scroller.mode = ScrollerMode::Fling;
    scroller.start_x = *start_x;
    scroller.start_y = *start_y;
    scroller.curr_x = *start_x;
    scroller.curr_y = *start_y;
    scroller.final_x = start_x.saturating_add(dist_x).clamp(*min_x, *max_x);
    scroller.final_y = start_y.saturating_add(dist_y).clamp(*min_y, *max_y);
    scroller.velocity_x = *vx as f32;
    scroller.velocity_y = *vy as f32;
    scroller.start_time = now;
    scroller.duration = duration_ms;
    scroller.finished = duration_ms == 0;
    Ok(Some(DexExecutionResult::Void))
}

fn compute_scroll_offset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let now = call.vm().main_thread_uptime_millis();
    let key = map_identity_key(receiver);
    let mut input = call.vm().framework().input.borrow_mut();
    let Some(scroller) = input.scrollers.get_mut(&key) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if scroller.finished {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let elapsed = now.saturating_sub(scroller.start_time);
    if scroller.duration <= 0 || elapsed >= scroller.duration {
        scroller.curr_x = scroller.final_x;
        scroller.curr_y = scroller.final_y;
        scroller.velocity_x = 0.0;
        scroller.velocity_y = 0.0;
        scroller.finished = true;
        return Ok(Some(DexExecutionResult::Int(1)));
    }
    let t = (elapsed as f32 / scroller.duration as f32).clamp(0.0, 1.0);
    let eased = match scroller.mode {
        ScrollerMode::Scroll => t,
        ScrollerMode::Fling => 1.0 - (1.0 - t) * (1.0 - t),
    };
    scroller.curr_x =
        scroller.start_x + ((scroller.final_x - scroller.start_x) as f32 * eased).round() as i32;
    scroller.curr_y =
        scroller.start_y + ((scroller.final_y - scroller.start_y) as f32 * eased).round() as i32;
    Ok(Some(DexExecutionResult::Int(1)))
}

fn abort_animation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(receiver);
    if let Some(scroller) = call
        .vm()
        .framework()
        .input
        .borrow_mut()
        .scrollers
        .get_mut(&key)
    {
        scroller.curr_x = scroller.final_x;
        scroller.curr_y = scroller.final_y;
        scroller.velocity_x = 0.0;
        scroller.velocity_y = 0.0;
        scroller.finished = true;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn extend_duration(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let DexValue::Int(extend) = args[1] else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let now = call.vm().main_thread_uptime_millis();
    let key = map_identity_key(&args[0]);
    if let Some(scroller) = call
        .vm()
        .framework()
        .input
        .borrow_mut()
        .scrollers
        .get_mut(&key)
    {
        let passed = now.saturating_sub(scroller.start_time);
        scroller.duration = passed.saturating_add(i64::from(extend.max(0)));
        scroller.finished = false;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn time_passed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let now = call.vm().main_thread_uptime_millis();
    let key = map_identity_key(receiver);
    let passed = call
        .vm()
        .framework()
        .input
        .borrow()
        .scrollers
        .get(&key)
        .map(|s| now.saturating_sub(s.start_time) as i32)
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(passed)))
}
