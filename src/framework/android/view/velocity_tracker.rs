use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::helpers::map_identity_key;
use crate::framework::state::{VelocitySample, VelocityTrackerData};
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};
use crate::input_dispatcher::{read_motion_event_data, ACTION_CANCEL, ACTION_DOWN, ACTION_MASK};

// cite: frameworks-base VelocityTracker.java#VelocityTracker, obtain, recycle, clear, addMovement, computeCurrentVelocity, getXVelocity, getYVelocity
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/view/VelocityTracker;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "obtain",
            proto: "()Landroid/view/VelocityTracker;",
            handler: obtain,
        },
        MethodSpec {
            name: "recycle",
            proto: "()V",
            handler: recycle,
        },
        MethodSpec {
            name: "clear",
            proto: "()V",
            handler: clear,
        },
        MethodSpec {
            name: "addMovement",
            proto: "(Landroid/view/MotionEvent;)V",
            handler: add_movement,
        },
        MethodSpec {
            name: "computeCurrentVelocity",
            proto: "(I)V",
            handler: compute_current_velocity,
        },
        MethodSpec {
            name: "computeCurrentVelocity",
            proto: "(IF)V",
            handler: compute_current_velocity,
        },
        MethodSpec {
            name: "getXVelocity",
            proto: "()F",
            handler: get_x_velocity,
        },
        MethodSpec {
            name: "getXVelocity",
            proto: "(I)F",
            handler: get_x_velocity,
        },
        MethodSpec {
            name: "getYVelocity",
            proto: "()F",
            handler: get_y_velocity,
        },
        MethodSpec {
            name: "getYVelocity",
            proto: "(I)F",
            handler: get_y_velocity,
        },
    ],
}];

fn arg_f32(value: &DexValue) -> Option<f32> {
    match value {
        DexValue::Float(v) => Some(*v),
        DexValue::Int(bits) => Some(f32::from_bits(*bits as u32)),
        _ => None,
    }
}

fn obtain(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let tracker = call
        .vm()
        .allocate_object("Landroid/view/VelocityTracker;".to_owned());
    let key = map_identity_key(&tracker);
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .velocity_trackers
        .insert(key, VelocityTrackerData::default());
    Ok(Some(DexExecutionResult::Value(tracker)))
}

fn recycle(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.args().and_then(|a| a.first()) {
        let key = map_identity_key(receiver);
        call.vm()
            .framework()
            .input
            .borrow_mut()
            .velocity_trackers
            .remove(&key);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.args().and_then(|a| a.first()) {
        let key = map_identity_key(receiver);
        if let Some(tracker) = call
            .vm()
            .framework()
            .input
            .borrow_mut()
            .velocity_trackers
            .get_mut(&key)
        {
            tracker.samples.clear();
            tracker.velocities.clear();
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn add_movement(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let Some(data) = read_motion_event_data(call.vm(), &args[1]) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let tracker = input
        .velocity_trackers
        .entry(key)
        .or_insert_with(VelocityTrackerData::default);

    let action_masked = data.action & ACTION_MASK;
    if action_masked == ACTION_DOWN || action_masked == ACTION_CANCEL {
        tracker.samples.clear();
        tracker.velocities.clear();
    }

    for p in &data.pointers {
        let list = tracker.samples.entry(p.pointer_id).or_default();
        list.push(VelocitySample {
            time_ms: data.event_time,
            x: p.x + data.x_offset,
            y: p.y + data.y_offset,
        });
        if list.len() > 20 {
            list.remove(0);
        }
    }

    Ok(Some(DexExecutionResult::Void))
}

fn compute_current_velocity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() < 2 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let DexValue::Int(units) = args[1] else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let max_velocity = args.get(2).and_then(arg_f32).unwrap_or(f32::MAX);
    let units_f = units.max(1) as f32;

    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let Some(tracker) = input.velocity_trackers.get_mut(&key) else {
        return Ok(Some(DexExecutionResult::Void));
    };

    tracker.velocities.clear();
    for (&pointer_id, samples) in &tracker.samples {
        if samples.len() < 2 {
            tracker.velocities.insert(pointer_id, (0.0, 0.0));
            continue;
        }
        let newest = samples.last().unwrap();
        let cutoff = newest.time_ms.saturating_sub(100);
        let oldest = samples
            .iter()
            .find(|s| s.time_ms >= cutoff)
            .unwrap_or(&samples[0]);
        let dt_ms = (newest.time_ms - oldest.time_ms) as f32;
        if dt_ms <= 0.0 {
            tracker.velocities.insert(pointer_id, (0.0, 0.0));
            continue;
        }
        let vx = ((newest.x - oldest.x) / dt_ms * units_f).clamp(-max_velocity, max_velocity);
        let vy = ((newest.y - oldest.y) / dt_ms * units_f).clamp(-max_velocity, max_velocity);
        tracker.velocities.insert(pointer_id, (vx, vy));
    }

    Ok(Some(DexExecutionResult::Void))
}

fn get_x_velocity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Float(0.0))));
    };
    let Some(receiver) = args.first() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Float(0.0))));
    };
    let pointer_id = match args.get(1) {
        Some(DexValue::Int(id)) => Some(*id),
        _ => None,
    };
    let key = map_identity_key(receiver);
    let input = call.vm().framework().input.borrow();
    let vx = input
        .velocity_trackers
        .get(&key)
        .and_then(|t| match pointer_id {
            Some(id) => t.velocities.get(&id).map(|(vx, _)| *vx),
            None => t
                .velocities
                .get(&0)
                .or_else(|| t.velocities.values().next())
                .map(|(vx, _)| *vx),
        })
        .unwrap_or(0.0);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(vx))))
}

fn get_y_velocity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Float(0.0))));
    };
    let Some(receiver) = args.first() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Float(0.0))));
    };
    let pointer_id = match args.get(1) {
        Some(DexValue::Int(id)) => Some(*id),
        _ => None,
    };
    let key = map_identity_key(receiver);
    let input = call.vm().framework().input.borrow();
    let vy = input
        .velocity_trackers
        .get(&key)
        .and_then(|t| match pointer_id {
            Some(id) => t.velocities.get(&id).map(|(_, vy)| *vy),
            None => t
                .velocities
                .get(&0)
                .or_else(|| t.velocities.values().next())
                .map(|(_, vy)| *vy),
        })
        .unwrap_or(0.0);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(vy))))
}
