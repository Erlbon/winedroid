use crate::dex::{DexFieldId, DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexInvocation, DexInvokeKind, DexValue};
use crate::error::{Result, WinedroidError};
use crate::framework::helpers::{
    dex_value_is_object_like, map_identity_key, value_class_descriptor,
};
use crate::framework::state::{ActivePointer, MotionEventData, MotionPointerSample, WindowKind};
use crate::framework::vm::FrameworkVm;
use crate::input::{HostCursorKind, HostInputEvent, InputDispatchOutcome, PointerToolType};
use crate::trace;

// cite: frameworks-base MotionEvent.java#INVALID_POINTER_ID, ACTION_MASK, ACTION_POINTER_INDEX_MASK, ACTION_POINTER_INDEX_SHIFT, ACTION_DOWN, ACTION_UP, ACTION_MOVE, ACTION_CANCEL, ACTION_OUTSIDE, ACTION_POINTER_DOWN, ACTION_POINTER_UP, ACTION_HOVER_MOVE, ACTION_SCROLL, ACTION_HOVER_ENTER, ACTION_HOVER_EXIT
pub(crate) const INVALID_POINTER_ID: i32 = -1;
pub(crate) const ACTION_MASK: i32 = 0xff;
pub(crate) const ACTION_POINTER_INDEX_MASK: i32 = 0xff00;
pub(crate) const ACTION_POINTER_INDEX_SHIFT: i32 = 8;
pub(crate) const ACTION_DOWN: i32 = 0;
pub(crate) const ACTION_UP: i32 = 1;
pub(crate) const ACTION_MOVE: i32 = 2;
pub(crate) const ACTION_CANCEL: i32 = 3;
pub(crate) const ACTION_OUTSIDE: i32 = 4;
pub(crate) const ACTION_POINTER_DOWN: i32 = 5;
pub(crate) const ACTION_POINTER_UP: i32 = 6;
pub(crate) const ACTION_HOVER_MOVE: i32 = 7;
pub(crate) const ACTION_SCROLL: i32 = 8;
pub(crate) const ACTION_HOVER_ENTER: i32 = 9;
pub(crate) const ACTION_HOVER_EXIT: i32 = 10;

// cite: frameworks-base MotionEvent.java#AXIS_X, AXIS_Y, AXIS_PRESSURE, AXIS_SIZE, AXIS_ORIENTATION, AXIS_VSCROLL, AXIS_HSCROLL
pub(crate) const AXIS_X: i32 = 0;
pub(crate) const AXIS_Y: i32 = 1;
pub(crate) const AXIS_PRESSURE: i32 = 2;
pub(crate) const AXIS_SIZE: i32 = 3;
pub(crate) const AXIS_ORIENTATION: i32 = 8;
pub(crate) const AXIS_VSCROLL: i32 = 9;
pub(crate) const AXIS_HSCROLL: i32 = 10;

// cite: frameworks-base MotionEvent.java#BUTTON_PRIMARY, BUTTON_SECONDARY, BUTTON_TERTIARY, BUTTON_BACK, BUTTON_FORWARD
pub(crate) const BUTTON_PRIMARY: i32 = 1 << 0;
pub(crate) const BUTTON_SECONDARY: i32 = 1 << 1;
pub(crate) const BUTTON_TERTIARY: i32 = 1 << 2;
pub(crate) const BUTTON_BACK: i32 = 1 << 3;
pub(crate) const BUTTON_FORWARD: i32 = 1 << 4;

// cite: frameworks-base MotionEvent.java#TOOL_TYPE_UNKNOWN, TOOL_TYPE_FINGER, TOOL_TYPE_STYLUS, TOOL_TYPE_MOUSE, TOOL_TYPE_ERASER
pub(crate) const TOOL_TYPE_UNKNOWN: i32 = 0;
pub(crate) const TOOL_TYPE_FINGER: i32 = 1;
pub(crate) const TOOL_TYPE_STYLUS: i32 = 2;
pub(crate) const TOOL_TYPE_MOUSE: i32 = 3;
pub(crate) const TOOL_TYPE_ERASER: i32 = 4;

// cite: frameworks-base InputDevice.java#SOURCE_TOUCHSCREEN, SOURCE_MOUSE
pub(crate) const SOURCE_TOUCHSCREEN: i32 = 0x0000_1002;
pub(crate) const SOURCE_MOUSE: i32 = 0x0000_2002;

fn motion_field(name: &str, ty: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/MotionEvent;".to_owned(),
        type_descriptor: ty.to_owned(),
        name: name.to_owned(),
    }
}

fn view_field(name: &str, ty: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/View;".to_owned(),
        type_descriptor: ty.to_owned(),
        name: name.to_owned(),
    }
}

// cite: frameworks-base MotionEvent.java#obtain
pub(crate) fn allocate_motion_event(vm: &dyn FrameworkVm, data: MotionEventData) -> DexValue {
    let event = vm.allocate_object("Landroid/view/MotionEvent;".to_owned());
    let key = map_identity_key(&event);
    let primary = data.pointers.first();
    let x = primary.map(|p| p.x + data.x_offset).unwrap_or(0.0);
    let y = primary.map(|p| p.y + data.y_offset).unwrap_or(0.0);
    let pressure = primary.map(|p| p.pressure).unwrap_or(0.0);

    vm.write_stored_instance_field(
        &event,
        &motion_field("action", "I"),
        DexValue::Int(data.action),
    );
    vm.write_stored_instance_field(
        &event,
        &motion_field("metaState", "I"),
        DexValue::Int(data.meta_state),
    );
    vm.write_stored_instance_field(
        &event,
        &motion_field("downTime", "J"),
        DexValue::Long(data.down_time),
    );
    vm.write_stored_instance_field(
        &event,
        &motion_field("eventTime", "J"),
        DexValue::Long(data.event_time),
    );
    vm.write_stored_instance_field(&event, &motion_field("x", "F"), DexValue::Float(x));
    vm.write_stored_instance_field(&event, &motion_field("y", "F"), DexValue::Float(y));
    vm.write_stored_instance_field(
        &event,
        &motion_field("pressure", "F"),
        DexValue::Float(pressure),
    );
    vm.write_stored_instance_field(
        &event,
        &motion_field("source", "I"),
        DexValue::Int(data.source),
    );

    vm.framework()
        .input
        .borrow_mut()
        .motion_events
        .insert(key, data);
    event
}

pub(crate) fn read_motion_event_data(
    vm: &dyn FrameworkVm,
    event: &DexValue,
) -> Option<MotionEventData> {
    if !dex_value_is_object_like(event) {
        return None;
    }
    let key = map_identity_key(event);
    if let Some(data) = vm
        .framework()
        .input
        .borrow()
        .motion_events
        .get(&key)
        .cloned()
    {
        return Some(data);
    }

    let action = match vm.read_stored_instance_field(event, &motion_field("action", "I")) {
        Some(DexValue::Int(v)) => v,
        _ => return None,
    };
    let x = match vm.read_stored_instance_field(event, &motion_field("x", "F")) {
        Some(DexValue::Float(v)) => v,
        _ => 0.0,
    };
    let y = match vm.read_stored_instance_field(event, &motion_field("y", "F")) {
        Some(DexValue::Float(v)) => v,
        _ => 0.0,
    };
    let down_time = match vm.read_stored_instance_field(event, &motion_field("downTime", "J")) {
        Some(DexValue::Long(v)) => v,
        _ => 0,
    };
    let event_time = match vm.read_stored_instance_field(event, &motion_field("eventTime", "J")) {
        Some(DexValue::Long(v)) => v,
        _ => 0,
    };
    let meta_state = match vm.read_stored_instance_field(event, &motion_field("metaState", "I")) {
        Some(DexValue::Int(v)) => v,
        _ => 0,
    };
    let pressure = match vm.read_stored_instance_field(event, &motion_field("pressure", "F")) {
        Some(DexValue::Float(v)) => v,
        _ => 1.0,
    };
    let source = match vm.read_stored_instance_field(event, &motion_field("source", "I")) {
        Some(DexValue::Int(v)) => v,
        _ => SOURCE_TOUCHSCREEN,
    };

    Some(MotionEventData {
        action,
        down_time,
        event_time,
        source,
        device_id: 0,
        meta_state,
        button_state: 0,
        edge_flags: 0,
        flags: 0,
        x_offset: 0.0,
        y_offset: 0.0,
        pointers: vec![MotionPointerSample {
            pointer_id: 0,
            x,
            y,
            raw_x: x,
            raw_y: y,
            pressure,
            size: 1.0,
            tool_type: TOOL_TYPE_FINGER,
            vscroll: 0.0,
            hscroll: 0.0,
        }],
    })
}

pub(crate) fn update_motion_event_data(
    vm: &dyn FrameworkVm,
    event: &DexValue,
    mutate: impl FnOnce(&mut MotionEventData),
) -> Option<()> {
    let mut data = read_motion_event_data(vm, event)?;
    mutate(&mut data);
    let primary = data.pointers.first();
    let x = primary.map(|p| p.x + data.x_offset).unwrap_or(0.0);
    let y = primary.map(|p| p.y + data.y_offset).unwrap_or(0.0);
    vm.write_stored_instance_field(
        event,
        &motion_field("action", "I"),
        DexValue::Int(data.action),
    );
    vm.write_stored_instance_field(event, &motion_field("x", "F"), DexValue::Float(x));
    vm.write_stored_instance_field(event, &motion_field("y", "F"), DexValue::Float(y));
    vm.write_stored_instance_field(
        event,
        &motion_field("source", "I"),
        DexValue::Int(data.source),
    );
    let key = map_identity_key(event);
    vm.framework()
        .input
        .borrow_mut()
        .motion_events
        .insert(key, data);
    Some(())
}

// cite: frameworks-base ViewRootImpl.java#processPointerEvent, processGenericMotionEvent
pub(crate) fn dispatch_host_input(
    vm: &dyn FrameworkVm,
    event: &HostInputEvent,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    match event {
        HostInputEvent::PointerDown {
            pointer_id,
            x,
            y,
            button_state,
            tool_type,
            modifiers,
        } => dispatch_pointer_down(
            vm,
            *pointer_id,
            *x,
            *y,
            *button_state,
            *tool_type,
            *modifiers,
            depth,
        ),
        HostInputEvent::PointerMove {
            pointer_id,
            x,
            y,
            button_state,
            tool_type,
            modifiers,
        } => dispatch_pointer_move(
            vm,
            *pointer_id,
            *x,
            *y,
            *button_state,
            *tool_type,
            *modifiers,
            depth,
        ),
        HostInputEvent::PointerUp {
            pointer_id,
            x,
            y,
            button_state,
            tool_type,
            modifiers,
        } => dispatch_pointer_up(
            vm,
            *pointer_id,
            *x,
            *y,
            *button_state,
            *tool_type,
            *modifiers,
            depth,
        ),
        HostInputEvent::PointerCancel { pointer_id } => {
            dispatch_pointer_cancel(vm, *pointer_id, depth)
        }
        HostInputEvent::PointerHover { x, y, modifiers } => {
            dispatch_pointer_hover(vm, *x, *y, *modifiers, depth)
        }
        HostInputEvent::PointerHoverExit { x, y } => dispatch_pointer_hover_exit(vm, *x, *y, depth),
        HostInputEvent::Scroll {
            x,
            y,
            delta_x,
            delta_y,
            modifiers,
        } => dispatch_scroll_event(vm, *x, *y, *delta_x, *delta_y, *modifiers, depth),
    }
}

#[derive(Clone)]
struct OutsideWindowAction {
    kind: WindowKind,
    key: String,
    dialog_obj: Option<DexValue>,
    popup_obj: Option<DexValue>,
    root_view: Option<DexValue>,
    origin: (i32, i32),
    cancel_on_touch_outside: bool,
}

fn dispatch_pointer_down(
    vm: &dyn FrameworkVm,
    pointer_id: i32,
    screen_x: f32,
    screen_y: f32,
    button_state: i32,
    tool_type: PointerToolType,
    modifiers: i32,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let is_primary = {
        let input = vm.framework().input.borrow();
        input.active_pointers.is_empty()
    };

    let mut outside_handled = 0;
    if is_primary {
        let display_size = vm.display_size();
        let (hit, outside_actions, target_info) = {
            let mut window_state = vm.framework().window.borrow_mut();
            window_state.set_display_size(display_size.width(), display_size.height());
            let hit = window_state.hit_test_point(screen_x.round() as i32, screen_y.round() as i32);
            let outside_actions = hit
                .watch_outside_window_ids
                .iter()
                .filter_map(|id| window_state.windows.iter().find(|w| w.id == *id))
                .map(|w| OutsideWindowAction {
                    kind: w.kind,
                    key: w.key.clone(),
                    dialog_obj: w.dialog_obj.clone(),
                    popup_obj: w.popup_obj.clone(),
                    root_view: w.root_view.clone(),
                    origin: (w.resolved_frame.x, w.resolved_frame.y),
                    cancel_on_touch_outside: w.cancel_on_touch_outside,
                })
                .collect::<Vec<_>>();
            let target_info = hit.target_window_id.and_then(|id| {
                window_state.windows.iter().find(|w| w.id == id).map(|w| {
                    (
                        w.id,
                        w.key.clone(),
                        (w.resolved_frame.x, w.resolved_frame.y),
                        w.root_view.clone(),
                    )
                })
            });
            (hit, outside_actions, target_info)
        };

        for outside in outside_actions {
            if dispatch_outside_touch(vm, &outside, screen_x, screen_y, now, depth)? != 0 {
                outside_handled = 1;
            }
        }

        if hit.blocked_by_modal_window_id.is_some() {
            return Ok(InputDispatchOutcome {
                handled: 1,
                cursor: vm.framework().input.borrow().active_cursor,
            });
        }

        let mut input = vm.framework().input.borrow_mut();
        input.gesture_down_time = now;
        if let Some((wid, wkey, origin, root_view)) = target_info {
            input.captured_window_id = Some(wid);
            input.captured_window_key = Some(wkey);
            input.captured_window_origin = origin;
            input.captured_root_view = root_view;
        } else {
            input.captured_window_id = None;
            input.captured_window_key = None;
            input.captured_window_origin = (0, 0);
            input.captured_root_view = None;
        }
    }

    let (action, pointers, down_time, captured_root) = {
        let mut input = vm.framework().input.borrow_mut();
        let existing_idx = input
            .active_pointers
            .iter()
            .position(|p| p.pointer_id == pointer_id);
        let idx = if let Some(idx) = existing_idx {
            input.active_pointers[idx].screen_x = screen_x;
            input.active_pointers[idx].screen_y = screen_y;
            input.active_pointers[idx].tool_type = tool_type.android_code();
            idx
        } else {
            input.active_pointers.push(ActivePointer {
                pointer_id,
                screen_x,
                screen_y,
                tool_type: tool_type.android_code(),
            });
            input.active_pointers.len() - 1
        };
        let action = if input.active_pointers.len() == 1 {
            ACTION_DOWN
        } else {
            ACTION_POINTER_DOWN | ((idx as i32) << ACTION_POINTER_INDEX_SHIFT)
        };
        let origin = input.captured_window_origin;
        let samples = build_pointer_samples(&input.active_pointers, origin, 1.0);
        (
            action,
            samples,
            input.gesture_down_time,
            input.captured_root_view.clone(),
        )
    };

    let Some(root_view) = resolve_dispatch_root(vm, captured_root) else {
        return Ok(InputDispatchOutcome {
            handled: outside_handled,
            cursor: vm.framework().input.borrow().active_cursor,
        });
    };

    let source = if tool_type == PointerToolType::Mouse {
        SOURCE_MOUSE
    } else {
        SOURCE_TOUCHSCREEN
    };
    let motion = allocate_motion_event(
        vm,
        MotionEventData {
            action,
            down_time,
            event_time: now,
            source,
            device_id: 0,
            meta_state: modifiers,
            button_state,
            edge_flags: 0,
            flags: 0,
            x_offset: 0.0,
            y_offset: 0.0,
            pointers,
        },
    );
    trace::event(
        "input",
        format!("dispatch pointer down action={action} x={screen_x:.1} y={screen_y:.1}"),
    );
    let handled = dispatch_view_touch_event(vm, &root_view, &motion, depth)?;
    Ok(InputDispatchOutcome {
        handled: i32::from(handled != 0 || outside_handled != 0),
        cursor: vm.framework().input.borrow().active_cursor,
    })
}

fn dispatch_pointer_move(
    vm: &dyn FrameworkVm,
    pointer_id: i32,
    screen_x: f32,
    screen_y: f32,
    button_state: i32,
    tool_type: PointerToolType,
    modifiers: i32,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let (pointers, down_time, captured_root) = {
        let mut input = vm.framework().input.borrow_mut();
        let Some(ptr) = input
            .active_pointers
            .iter_mut()
            .find(|p| p.pointer_id == pointer_id)
        else {
            return Ok(InputDispatchOutcome {
                handled: 0,
                cursor: input.active_cursor,
            });
        };
        ptr.screen_x = screen_x;
        ptr.screen_y = screen_y;
        ptr.tool_type = tool_type.android_code();
        let origin = input.captured_window_origin;
        let samples = build_pointer_samples(&input.active_pointers, origin, 1.0);
        (
            samples,
            input.gesture_down_time,
            input.captured_root_view.clone(),
        )
    };

    let Some(root_view) = resolve_dispatch_root(vm, captured_root) else {
        return Ok(InputDispatchOutcome {
            handled: 0,
            cursor: vm.framework().input.borrow().active_cursor,
        });
    };

    let source = if tool_type == PointerToolType::Mouse {
        SOURCE_MOUSE
    } else {
        SOURCE_TOUCHSCREEN
    };
    let motion = allocate_motion_event(
        vm,
        MotionEventData {
            action: ACTION_MOVE,
            down_time,
            event_time: now,
            source,
            device_id: 0,
            meta_state: modifiers,
            button_state,
            edge_flags: 0,
            flags: 0,
            x_offset: 0.0,
            y_offset: 0.0,
            pointers,
        },
    );
    let handled = dispatch_view_touch_event(vm, &root_view, &motion, depth)?;
    Ok(InputDispatchOutcome {
        handled,
        cursor: vm.framework().input.borrow().active_cursor,
    })
}

fn dispatch_pointer_up(
    vm: &dyn FrameworkVm,
    pointer_id: i32,
    screen_x: f32,
    screen_y: f32,
    button_state: i32,
    tool_type: PointerToolType,
    modifiers: i32,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let (action, pointers, down_time, captured_root, is_final) = {
        let mut input = vm.framework().input.borrow_mut();
        let Some(idx) = input
            .active_pointers
            .iter()
            .position(|p| p.pointer_id == pointer_id)
        else {
            return Ok(InputDispatchOutcome {
                handled: 0,
                cursor: input.active_cursor,
            });
        };
        input.active_pointers[idx].screen_x = screen_x;
        input.active_pointers[idx].screen_y = screen_y;
        let is_final = input.active_pointers.len() == 1;
        let action = if is_final {
            ACTION_UP
        } else {
            ACTION_POINTER_UP | ((idx as i32) << ACTION_POINTER_INDEX_SHIFT)
        };
        let origin = input.captured_window_origin;
        let samples = build_pointer_samples(&input.active_pointers, origin, 0.0);
        let down_time = input.gesture_down_time;
        let captured_root = input.captured_root_view.clone();
        input.active_pointers.remove(idx);
        if is_final {
            input.clear_pointer_capture();
        }
        (action, samples, down_time, captured_root, is_final)
    };

    let Some(root_view) = resolve_dispatch_root(vm, captured_root) else {
        return Ok(InputDispatchOutcome {
            handled: 0,
            cursor: vm.framework().input.borrow().active_cursor,
        });
    };

    let source = if tool_type == PointerToolType::Mouse {
        SOURCE_MOUSE
    } else {
        SOURCE_TOUCHSCREEN
    };
    let motion = allocate_motion_event(
        vm,
        MotionEventData {
            action,
            down_time,
            event_time: now,
            source,
            device_id: 0,
            meta_state: modifiers,
            button_state,
            edge_flags: 0,
            flags: 0,
            x_offset: 0.0,
            y_offset: 0.0,
            pointers,
        },
    );
    let handled = dispatch_view_touch_event(vm, &root_view, &motion, depth)?;
    let _ = is_final;
    Ok(InputDispatchOutcome {
        handled,
        cursor: vm.framework().input.borrow().active_cursor,
    })
}

fn dispatch_pointer_cancel(
    vm: &dyn FrameworkVm,
    _pointer_id: Option<i32>,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let (pointers, down_time, captured_root) = {
        let mut input = vm.framework().input.borrow_mut();
        if input.active_pointers.is_empty() {
            input.clear_pointer_capture();
            return Ok(InputDispatchOutcome {
                handled: 0,
                cursor: input.active_cursor,
            });
        }
        let origin = input.captured_window_origin;
        let samples = build_pointer_samples(&input.active_pointers, origin, 0.0);
        let down_time = input.gesture_down_time;
        let captured_root = input.captured_root_view.clone();
        input.clear_pointer_capture();
        (samples, down_time, captured_root)
    };

    let Some(root_view) = resolve_dispatch_root(vm, captured_root) else {
        return Ok(InputDispatchOutcome {
            handled: 0,
            cursor: vm.framework().input.borrow().active_cursor,
        });
    };

    let motion = allocate_motion_event(
        vm,
        MotionEventData {
            action: ACTION_CANCEL,
            down_time,
            event_time: now,
            source: SOURCE_TOUCHSCREEN,
            device_id: 0,
            meta_state: 0,
            button_state: 0,
            edge_flags: 0,
            flags: 0,
            x_offset: 0.0,
            y_offset: 0.0,
            pointers,
        },
    );
    let handled = dispatch_view_touch_event(vm, &root_view, &motion, depth)?;
    Ok(InputDispatchOutcome {
        handled,
        cursor: vm.framework().input.borrow().active_cursor,
    })
}

// cite: frameworks-base ViewRootImpl.java#processPointerEvent, maybeUpdatePointerIcon
fn dispatch_pointer_hover(
    vm: &dyn FrameworkVm,
    screen_x: f32,
    screen_y: f32,
    modifiers: i32,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let display_size = vm.display_size();
    let target = {
        let mut window_state = vm.framework().window.borrow_mut();
        window_state.set_display_size(display_size.width(), display_size.height());
        let hit = window_state.hit_test_point(screen_x.round() as i32, screen_y.round() as i32);
        hit.target_window_id.and_then(|id| {
            window_state.windows.iter().find(|w| w.id == id).map(|w| {
                (
                    w.id,
                    w.key.clone(),
                    (w.resolved_frame.x, w.resolved_frame.y),
                    w.root_view.clone(),
                )
            })
        })
    };

    let prev_hover_id = vm.framework().input.borrow().hover_window_id;
    let next_hover_id = target.as_ref().map(|(id, _, _, _)| *id);
    let mut handled = 0;

    if prev_hover_id != next_hover_id {
        if let Some(prev_id) = prev_hover_id {
            let prev_root = vm
                .framework()
                .window
                .borrow()
                .windows
                .iter()
                .find(|w| w.id == prev_id)
                .and_then(|w| {
                    Some((
                        w.root_view.clone(),
                        (w.resolved_frame.x, w.resolved_frame.y),
                    ))
                });
            if let Some((root_opt, origin)) = prev_root {
                if let Some(root) = resolve_dispatch_root(vm, root_opt) {
                    let exit_event = allocate_single_motion_event(
                        vm,
                        ACTION_HOVER_EXIT,
                        screen_x,
                        screen_y,
                        origin,
                        SOURCE_MOUSE,
                        TOOL_TYPE_MOUSE,
                        modifiers,
                        0,
                        0.0,
                        0.0,
                        now,
                    );
                    handled |= dispatch_view_hover_event(vm, &root, &exit_event, depth)?;
                }
            }
        }
        {
            let mut input = vm.framework().input.borrow_mut();
            input.hover_window_id = next_hover_id;
            input.hover_window_key = target.as_ref().map(|(_, k, _, _)| k.clone());
        }
        if let Some((_, _, origin, root_opt)) = target.as_ref() {
            if let Some(root) = resolve_dispatch_root(vm, root_opt.clone()) {
                let enter_event = allocate_single_motion_event(
                    vm,
                    ACTION_HOVER_ENTER,
                    screen_x,
                    screen_y,
                    *origin,
                    SOURCE_MOUSE,
                    TOOL_TYPE_MOUSE,
                    modifiers,
                    0,
                    0.0,
                    0.0,
                    now,
                );
                handled |= dispatch_view_hover_event(vm, &root, &enter_event, depth)?;
            }
        }
    }

    let mut cursor = HostCursorKind::Default;
    if let Some((_, _, origin, root_opt)) = target {
        if let Some(root) = resolve_dispatch_root(vm, root_opt) {
            let move_event = allocate_single_motion_event(
                vm,
                ACTION_HOVER_MOVE,
                screen_x,
                screen_y,
                origin,
                SOURCE_MOUSE,
                TOOL_TYPE_MOUSE,
                modifiers,
                0,
                0.0,
                0.0,
                now,
            );
            handled |= dispatch_view_hover_event(vm, &root, &move_event, depth)?;
            cursor = resolve_cursor_for_view(vm, &root, &move_event);
        }
    }

    vm.framework().input.borrow_mut().active_cursor = cursor;
    Ok(InputDispatchOutcome { handled, cursor })
}

fn dispatch_pointer_hover_exit(
    vm: &dyn FrameworkVm,
    screen_x: f32,
    screen_y: f32,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let prev_hover_id = {
        let mut input = vm.framework().input.borrow_mut();
        input.active_cursor = HostCursorKind::Default;
        input.hover_window_key = None;
        input.hover_window_id.take()
    };
    let mut handled = 0;
    if let Some(prev_id) = prev_hover_id {
        let prev_root = vm
            .framework()
            .window
            .borrow()
            .windows
            .iter()
            .find(|w| w.id == prev_id)
            .map(|w| {
                (
                    w.root_view.clone(),
                    (w.resolved_frame.x, w.resolved_frame.y),
                )
            });
        if let Some((root_opt, origin)) = prev_root {
            if let Some(root) = resolve_dispatch_root(vm, root_opt) {
                let exit_event = allocate_single_motion_event(
                    vm,
                    ACTION_HOVER_EXIT,
                    screen_x,
                    screen_y,
                    origin,
                    SOURCE_MOUSE,
                    TOOL_TYPE_MOUSE,
                    0,
                    0,
                    0.0,
                    0.0,
                    now,
                );
                handled = dispatch_view_hover_event(vm, &root, &exit_event, depth)?;
            }
        }
    }
    Ok(InputDispatchOutcome {
        handled,
        cursor: HostCursorKind::Default,
    })
}

// cite: frameworks-base ViewRootImpl.java#processGenericMotionEvent
// cite: frameworks-base MotionEvent.java#ACTION_SCROLL, AXIS_VSCROLL, AXIS_HSCROLL
fn dispatch_scroll_event(
    vm: &dyn FrameworkVm,
    screen_x: f32,
    screen_y: f32,
    delta_x: f32,
    delta_y: f32,
    modifiers: i32,
    depth: usize,
) -> Result<InputDispatchOutcome> {
    let now = vm.main_thread_uptime_millis();
    let display_size = vm.display_size();
    let target = {
        let mut window_state = vm.framework().window.borrow_mut();
        window_state.set_display_size(display_size.width(), display_size.height());
        let hit = window_state.hit_test_point(screen_x.round() as i32, screen_y.round() as i32);
        hit.target_window_id.and_then(|id| {
            window_state.windows.iter().find(|w| w.id == id).map(|w| {
                (
                    (w.resolved_frame.x, w.resolved_frame.y),
                    w.root_view.clone(),
                )
            })
        })
    };

    let (origin, root_opt) = target.unwrap_or(((0, 0), None));
    let Some(root) = resolve_dispatch_root(vm, root_opt) else {
        return Ok(InputDispatchOutcome {
            handled: 0,
            cursor: vm.framework().input.borrow().active_cursor,
        });
    };

    let scroll_event = allocate_single_motion_event(
        vm,
        ACTION_SCROLL,
        screen_x,
        screen_y,
        origin,
        SOURCE_MOUSE,
        TOOL_TYPE_MOUSE,
        modifiers,
        0,
        delta_y,
        delta_x,
        now,
    );
    let handled = dispatch_view_generic_motion_event(vm, &root, &scroll_event, depth)?;
    Ok(InputDispatchOutcome {
        handled,
        cursor: vm.framework().input.borrow().active_cursor,
    })
}

// cite: frameworks-base Dialog.java#onTouchEvent
// cite: frameworks-base PopupWindow.java#onTouchEvent
fn dispatch_outside_touch(
    vm: &dyn FrameworkVm,
    outside: &OutsideWindowAction,
    screen_x: f32,
    screen_y: f32,
    now: i64,
    depth: usize,
) -> Result<i32> {
    if outside.kind == WindowKind::Dialog && outside.cancel_on_touch_outside {
        if let Some(dialog) = &outside.dialog_obj {
            let invocation = DexInvocation {
                kind: DexInvokeKind::Virtual,
                range: false,
                method_index: 0,
                argument_registers: Default::default(),
                arguments: smallvec::smallvec![dialog.clone()],
            };
            vm.dialog_cancel_runtime_view(&invocation, depth + 1)?;
            return Ok(1);
        }
    }
    if outside.kind == WindowKind::Popup && outside.cancel_on_touch_outside {
        if let Some(popup) = &outside.popup_obj {
            let invocation = DexInvocation {
                kind: DexInvokeKind::Virtual,
                range: false,
                method_index: 0,
                argument_registers: Default::default(),
                arguments: smallvec::smallvec![popup.clone()],
            };
            let _ = vm.dismiss_popup_window(&invocation);
            return Ok(1);
        }
        vm.framework()
            .window
            .borrow_mut()
            .remove_window(&outside.key);
        return Ok(1);
    }
    if let Some(root) = &outside.root_view {
        let motion = allocate_single_motion_event(
            vm,
            ACTION_OUTSIDE,
            screen_x,
            screen_y,
            outside.origin,
            SOURCE_TOUCHSCREEN,
            TOOL_TYPE_FINGER,
            0,
            0,
            0.0,
            0.0,
            now,
        );
        return dispatch_view_touch_event(vm, root, &motion, depth + 1);
    }
    Ok(0)
}

fn build_pointer_samples(
    pointers: &[ActivePointer],
    origin: (i32, i32),
    pressure: f32,
) -> Vec<MotionPointerSample> {
    pointers
        .iter()
        .map(|p| MotionPointerSample {
            pointer_id: p.pointer_id,
            x: p.screen_x - origin.0 as f32,
            y: p.screen_y - origin.1 as f32,
            raw_x: p.screen_x,
            raw_y: p.screen_y,
            pressure,
            size: 1.0,
            tool_type: p.tool_type,
            vscroll: 0.0,
            hscroll: 0.0,
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn allocate_single_motion_event(
    vm: &dyn FrameworkVm,
    action: i32,
    screen_x: f32,
    screen_y: f32,
    origin: (i32, i32),
    source: i32,
    tool_type: i32,
    meta_state: i32,
    button_state: i32,
    vscroll: f32,
    hscroll: f32,
    now: i64,
) -> DexValue {
    allocate_motion_event(
        vm,
        MotionEventData {
            action,
            down_time: now,
            event_time: now,
            source,
            device_id: 0,
            meta_state,
            button_state,
            edge_flags: 0,
            flags: 0,
            x_offset: 0.0,
            y_offset: 0.0,
            pointers: vec![MotionPointerSample {
                pointer_id: 0,
                x: screen_x - origin.0 as f32,
                y: screen_y - origin.1 as f32,
                raw_x: screen_x,
                raw_y: screen_y,
                pressure: 0.0,
                size: 1.0,
                tool_type,
                vscroll,
                hscroll,
            }],
        },
    )
}

fn resolve_dispatch_root(vm: &dyn FrameworkVm, preferred: Option<DexValue>) -> Option<DexValue> {
    if let Some(view) = preferred {
        if dex_value_is_object_like(&view) {
            return Some(view);
        }
    }
    let root = vm
        .framework()
        .view
        .borrow()
        .runtime_view_roots
        .last()
        .cloned()?;
    let id = root.view_key.strip_prefix("object:")?.parse::<u64>().ok()?;
    Some(DexValue::Object(crate::dex_interpreter::DexObjectRef {
        id,
        class_descriptor: std::rc::Rc::from(root.class_descriptor),
    }))
}

// cite: frameworks-base View.java#onResolvePointerIcon
// cite: frameworks-base PointerIcon.java#TYPE_ARROW, TYPE_HAND, TYPE_TEXT, TYPE_CROSSHAIR, TYPE_GRAB, TYPE_GRABBING
fn resolve_cursor_for_view(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
) -> HostCursorKind {
    let children = vm
        .framework()
        .view
        .borrow()
        .view_group_children
        .get(&map_identity_key(view))
        .cloned()
        .unwrap_or_default();
    for child in children.iter().rev() {
        let (inside, off_x, off_y) = child_contains_event_point(vm, child, event);
        if !inside {
            continue;
        }
        if off_x != 0.0 || off_y != 0.0 {
            let _ = update_motion_event_data(vm, event, |d| {
                d.x_offset -= off_x;
                d.y_offset -= off_y;
            });
        }
        let child_cursor = resolve_cursor_for_view(vm, child, event);
        if off_x != 0.0 || off_y != 0.0 {
            let _ = update_motion_event_data(vm, event, |d| {
                d.x_offset += off_x;
                d.y_offset += off_y;
            });
        }
        if child_cursor != HostCursorKind::Default {
            return child_cursor;
        }
    }

    if let Some(icon) = vm.read_stored_instance_field(
        view,
        &view_field("mPointerIcon", "Landroid/view/PointerIcon;"),
    ) {
        let icon_type_field = DexFieldId {
            class_descriptor: "Landroid/view/PointerIcon;".to_owned(),
            type_descriptor: "I".to_owned(),
            name: "mType".to_owned(),
        };
        if let Some(DexValue::Int(icon_type)) =
            vm.read_stored_instance_field(&icon, &icon_type_field)
        {
            return match icon_type {
                1002 => HostCursorKind::Pointer,
                1007 => HostCursorKind::Crosshair,
                1008 => HostCursorKind::Text,
                1020 => HostCursorKind::Grab,
                1021 => HostCursorKind::Grabbing,
                _ => HostCursorKind::Default,
            };
        }
    }
    if let Some(desc) = value_class_descriptor(view) {
        if vm.descriptor_matches_type(desc, "Landroid/widget/EditText;") {
            return HostCursorKind::Text;
        }
    }
    HostCursorKind::Default
}

fn execute_guest_motion_bool_method(
    vm: &dyn FrameworkVm,
    receiver: &DexValue,
    class_descriptor: &str,
    method_name: &str,
    event: &DexValue,
    depth: usize,
) -> Result<Option<i32>> {
    let method = DexMethodId {
        class_descriptor: class_descriptor.to_owned(),
        name: method_name.to_owned(),
        proto: DexProto {
            shorty: "ZL".to_owned(),
            return_type: "Z".to_owned(),
            parameters: vec!["Landroid/view/MotionEvent;".to_owned()],
        },
    };
    let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
    else {
        return Ok(None);
    };
    match vm.execute_method(
        None,
        &resolved,
        Some(&[receiver.clone(), event.clone()]),
        depth + 1,
    )? {
        DexExecutionResult::Int(value) => Ok(Some(i32::from(value != 0))),
        DexExecutionResult::Parked(execution) => {
            vm.discard_parked_execution(&execution);
            Err(WinedroidError::new(format!(
                "View.{method_name} parked without a guest-thread scheduler"
            )))
        }
        other => Err(WinedroidError::new(format!(
            "View.{method_name} did not return boolean\nresult: {other}"
        ))),
    }
}

fn execute_view_motion_listener(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    listener_field: &DexFieldId,
    method_name: &str,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(listener) = vm.read_stored_instance_field(view, listener_field) else {
        return Ok(0);
    };
    if !dex_value_is_object_like(&listener) {
        return Ok(0);
    }
    let Some(class_descriptor) = value_class_descriptor(&listener) else {
        return Ok(0);
    };
    let method = DexMethodId {
        class_descriptor: class_descriptor.to_owned(),
        name: method_name.to_owned(),
        proto: DexProto {
            shorty: "ZLL".to_owned(),
            return_type: "Z".to_owned(),
            parameters: vec![
                "Landroid/view/View;".to_owned(),
                "Landroid/view/MotionEvent;".to_owned(),
            ],
        },
    };
    let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
    else {
        return Ok(0);
    };
    match vm.execute_method(
        None,
        &resolved,
        Some(&[listener, view.clone(), event.clone()]),
        depth + 1,
    )? {
        DexExecutionResult::Int(value) => Ok(i32::from(value != 0)),
        DexExecutionResult::Parked(execution) => {
            vm.discard_parked_execution(&execution);
            Err(WinedroidError::new(format!(
                "{method_name} listener parked without a guest-thread scheduler"
            )))
        }
        other => Err(WinedroidError::new(format!(
            "{method_name} listener did not return boolean\nresult: {other}"
        ))),
    }
}

fn child_view_bounds(vm: &dyn FrameworkVm, child: &DexValue) -> Option<(i32, i32, i32, i32)> {
    let left = vm.read_view_bound(child, "left");
    let top = vm.read_view_bound(child, "top");
    let right = vm.read_view_bound(child, "right");
    let bottom = vm.read_view_bound(child, "bottom");
    if right > left && bottom > top {
        Some((left, top, right, bottom))
    } else {
        None
    }
}

fn child_contains_event_point(
    vm: &dyn FrameworkVm,
    child: &DexValue,
    event: &DexValue,
) -> (bool, f32, f32) {
    let Some(bounds) = child_view_bounds(vm, child) else {
        return (false, 0.0, 0.0);
    };
    let Some(data) = read_motion_event_data(vm, event) else {
        return (false, 0.0, 0.0);
    };
    let Some(primary) = data.pointers.first() else {
        return (false, 0.0, 0.0);
    };
    let x = primary.x + data.x_offset;
    let y = primary.y + data.y_offset;
    let inside =
        x >= bounds.0 as f32 && x < bounds.2 as f32 && y >= bounds.1 as f32 && y < bounds.3 as f32;
    (inside, bounds.0 as f32, bounds.1 as f32)
}

// cite: frameworks-base ViewGroup.java#dispatchTouchEvent, onInterceptTouchEvent, requestDisallowInterceptTouchEvent
// cite: frameworks-base View.java#dispatchTouchEvent, onTouchEvent
pub(crate) fn dispatch_view_touch_event(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };

    if let Some(handled) = execute_guest_motion_bool_method(
        vm,
        view,
        class_descriptor,
        "dispatchTouchEvent",
        event,
        depth,
    )? {
        return Ok(handled);
    }

    dispatch_view_touch_event_default(vm, view, event, depth)
}

// cite: frameworks-base ViewGroup.java#dispatchTouchEvent, onInterceptTouchEvent, requestDisallowInterceptTouchEvent
// cite: frameworks-base View.java#dispatchTouchEvent
pub(crate) fn dispatch_view_touch_event_default(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };

    let disallow_intercept = matches!(
        vm.read_stored_instance_field(
            view,
            &DexFieldId {
                class_descriptor: "Landroid/view/ViewGroup;".to_owned(),
                type_descriptor: "Z".to_owned(),
                name: "disallowIntercept".to_owned(),
            }
        ),
        Some(DexValue::Int(v)) if v != 0
    );

    let mut intercepted = false;
    if !disallow_intercept {
        if let Some(val) = execute_guest_motion_bool_method(
            vm,
            view,
            class_descriptor,
            "onInterceptTouchEvent",
            event,
            depth,
        )? {
            intercepted = val != 0;
        }
    }

    if !intercepted {
        let children = vm
            .framework()
            .view
            .borrow()
            .view_group_children
            .get(&map_identity_key(view))
            .cloned()
            .unwrap_or_default();
        for child in children.iter().rev() {
            let (inside, off_x, off_y) = child_contains_event_point(vm, child, event);
            if !inside {
                continue;
            }
            if off_x != 0.0 || off_y != 0.0 {
                let _ = update_motion_event_data(vm, event, |d| {
                    d.x_offset -= off_x;
                    d.y_offset -= off_y;
                });
            }
            let child_handled = dispatch_view_touch_event(vm, child, event, depth + 1)?;
            if off_x != 0.0 || off_y != 0.0 {
                let _ = update_motion_event_data(vm, event, |d| {
                    d.x_offset += off_x;
                    d.y_offset += off_y;
                });
            }
            if child_handled != 0 {
                return Ok(1);
            }
        }
    }

    if execute_view_motion_listener(
        vm,
        view,
        &view_field("onTouchListener", "Landroid/view/View$OnTouchListener;"),
        "onTouch",
        event,
        depth,
    )? != 0
    {
        return Ok(1);
    }

    if let Some(handled) =
        execute_guest_motion_bool_method(vm, view, class_descriptor, "onTouchEvent", event, depth)?
    {
        return Ok(handled);
    }

    builtin_view_on_touch_event(vm, view, event, depth)
}

// cite: frameworks-base View.java#onTouchEvent
// cite: frameworks-base AbsSeekBar.java#onTouchEvent, trackTouchEvent
// cite: frameworks-base TextView.java#onTouchEvent
pub(crate) fn builtin_view_on_touch_event(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(data) = read_motion_event_data(vm, event) else {
        return Ok(0);
    };
    let action_masked = data.action & ACTION_MASK;

    if let Some(class_descriptor) = value_class_descriptor(view) {
        if vm.descriptor_matches_type(class_descriptor, "Landroid/widget/AbsSeekBar;") {
            return handle_seek_bar_touch(vm, view, &data, action_masked, depth);
        }
        if vm.descriptor_matches_type(class_descriptor, "Landroid/widget/EditText;") {
            if action_masked == ACTION_DOWN || action_masked == ACTION_UP {
                vm.write_stored_instance_field(view, &view_field("focused", "Z"), DexValue::Int(1));
            }
            return Ok(1);
        }
    }

    let view_key = map_identity_key(view);
    let is_clickable = vm
        .framework()
        .view
        .borrow()
        .view_click_listeners
        .contains_key(&view_key)
        || vm
            .framework()
            .view
            .borrow()
            .view_declared_on_click_handlers
            .contains_key(&view_key)
        || matches!(
            vm.read_stored_instance_field(view, &view_field("clickable", "Z")),
            Some(DexValue::Int(v)) if v != 0
        );
    let has_long_click_listener = vm
        .read_stored_instance_field(
            view,
            &view_field(
                "onLongClickListener",
                "Landroid/view/View$OnLongClickListener;",
            ),
        )
        .is_some_and(|v| dex_value_is_object_like(&v));
    let is_long_clickable = has_long_click_listener
        || matches!(
            vm.read_stored_instance_field(view, &view_field("longClickable", "Z")),
            Some(DexValue::Int(v)) if v != 0
        );

    if !is_clickable && !is_long_clickable {
        return Ok(0);
    }

    match action_masked {
        ACTION_DOWN => {
            vm.write_stored_instance_field(view, &view_field("pressed", "Z"), DexValue::Int(1));
            Ok(1)
        }
        ACTION_UP => {
            vm.write_stored_instance_field(view, &view_field("pressed", "Z"), DexValue::Int(0));
            let held_ms = data.event_time.saturating_sub(data.down_time);
            if has_long_click_listener && held_ms >= 500 {
                if perform_view_long_click(vm, view, depth)? != 0 {
                    return Ok(1);
                }
            }
            if is_clickable {
                let invocation = DexInvocation {
                    kind: DexInvokeKind::Virtual,
                    range: false,
                    method_index: 0,
                    argument_registers: Default::default(),
                    arguments: smallvec::smallvec![view.clone()],
                };
                let _ = vm.perform_view_click(&invocation, depth + 1)?;
            }
            Ok(1)
        }
        ACTION_CANCEL => {
            vm.write_stored_instance_field(view, &view_field("pressed", "Z"), DexValue::Int(0));
            Ok(1)
        }
        ACTION_MOVE => Ok(1),
        _ => Ok(0),
    }
}

// cite: frameworks-base AbsSeekBar.java#onTouchEvent, trackTouchEvent
// cite: frameworks-base SeekBar.java#onProgressRefresh, onStartTrackingTouch, onStopTrackingTouch
fn handle_seek_bar_touch(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    data: &MotionEventData,
    action_masked: i32,
    depth: usize,
) -> Result<i32> {
    let width =
        (vm.read_view_bound(view, "right") - vm.read_view_bound(view, "left")).max(1) as f32;
    let max_field = DexFieldId {
        class_descriptor: "Landroid/widget/ProgressBar;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mMax".to_owned(),
    };
    let progress_field = DexFieldId {
        class_descriptor: "Landroid/widget/ProgressBar;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mProgress".to_owned(),
    };
    let max_val = match vm.read_stored_instance_field(view, &max_field) {
        Some(DexValue::Int(v)) if v > 0 => v,
        _ => 100,
    };
    let local_x = data
        .pointers
        .first()
        .map(|p| p.x + data.x_offset)
        .unwrap_or(0.0);
    let ratio = (local_x / width).clamp(0.0, 1.0);
    let new_progress = (ratio * max_val as f32).round() as i32;

    let listener = vm.read_stored_instance_field(
        view,
        &DexFieldId {
            class_descriptor: "Landroid/widget/SeekBar;".to_owned(),
            type_descriptor: "Landroid/widget/SeekBar$OnSeekBarChangeListener;".to_owned(),
            name: "mOnSeekBarChangeListener".to_owned(),
        },
    );

    match action_masked {
        ACTION_DOWN => {
            vm.write_stored_instance_field(view, &view_field("pressed", "Z"), DexValue::Int(1));
            vm.write_stored_instance_field(view, &progress_field, DexValue::Int(new_progress));
            invoke_seek_bar_tracking(vm, listener.as_ref(), view, "onStartTrackingTouch", depth)?;
            invoke_seek_bar_progress(vm, listener.as_ref(), view, new_progress, depth)?;
            vm.framework().view.borrow_mut().request_draw_traversal();
            Ok(1)
        }
        ACTION_MOVE => {
            vm.write_stored_instance_field(view, &progress_field, DexValue::Int(new_progress));
            invoke_seek_bar_progress(vm, listener.as_ref(), view, new_progress, depth)?;
            vm.framework().view.borrow_mut().request_draw_traversal();
            Ok(1)
        }
        ACTION_UP | ACTION_CANCEL => {
            vm.write_stored_instance_field(view, &view_field("pressed", "Z"), DexValue::Int(0));
            if action_masked == ACTION_UP {
                vm.write_stored_instance_field(view, &progress_field, DexValue::Int(new_progress));
                invoke_seek_bar_progress(vm, listener.as_ref(), view, new_progress, depth)?;
            }
            invoke_seek_bar_tracking(vm, listener.as_ref(), view, "onStopTrackingTouch", depth)?;
            vm.framework().view.borrow_mut().request_draw_traversal();
            Ok(1)
        }
        _ => Ok(0),
    }
}

fn invoke_seek_bar_tracking(
    vm: &dyn FrameworkVm,
    listener: Option<&DexValue>,
    seek_bar: &DexValue,
    method_name: &str,
    depth: usize,
) -> Result<()> {
    let Some(listener) = listener.filter(|v| dex_value_is_object_like(v)) else {
        return Ok(());
    };
    let Some(desc) = value_class_descriptor(listener) else {
        return Ok(());
    };
    let method = DexMethodId {
        class_descriptor: desc.to_owned(),
        name: method_name.to_owned(),
        proto: DexProto {
            shorty: "VL".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec!["Landroid/widget/SeekBar;".to_owned()],
        },
    };
    if let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? {
        let _ = vm.execute_method(
            None,
            &resolved,
            Some(&[listener.clone(), seek_bar.clone()]),
            depth + 1,
        )?;
    }
    Ok(())
}

fn invoke_seek_bar_progress(
    vm: &dyn FrameworkVm,
    listener: Option<&DexValue>,
    seek_bar: &DexValue,
    progress: i32,
    depth: usize,
) -> Result<()> {
    let Some(listener) = listener.filter(|v| dex_value_is_object_like(v)) else {
        return Ok(());
    };
    let Some(desc) = value_class_descriptor(listener) else {
        return Ok(());
    };
    let method = DexMethodId {
        class_descriptor: desc.to_owned(),
        name: "onProgressChanged".to_owned(),
        proto: DexProto {
            shorty: "VLIZ".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec![
                "Landroid/widget/SeekBar;".to_owned(),
                "I".to_owned(),
                "Z".to_owned(),
            ],
        },
    };
    if let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? {
        let _ = vm.execute_method(
            None,
            &resolved,
            Some(&[
                listener.clone(),
                seek_bar.clone(),
                DexValue::Int(progress),
                DexValue::Int(1),
            ]),
            depth + 1,
        )?;
    }
    Ok(())
}

// cite: frameworks-base View.java#performLongClick
pub(crate) fn perform_view_long_click(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(listener) = vm.read_stored_instance_field(
        view,
        &view_field(
            "onLongClickListener",
            "Landroid/view/View$OnLongClickListener;",
        ),
    ) else {
        return Ok(0);
    };
    if !dex_value_is_object_like(&listener) {
        return Ok(0);
    }
    let Some(class_descriptor) = value_class_descriptor(&listener) else {
        return Ok(0);
    };
    let method = DexMethodId {
        class_descriptor: class_descriptor.to_owned(),
        name: "onLongClick".to_owned(),
        proto: DexProto {
            shorty: "ZL".to_owned(),
            return_type: "Z".to_owned(),
            parameters: vec!["Landroid/view/View;".to_owned()],
        },
    };
    let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
    else {
        return Ok(0);
    };
    match vm.execute_method(None, &resolved, Some(&[listener, view.clone()]), depth + 1)? {
        DexExecutionResult::Int(value) => Ok(i32::from(value != 0)),
        DexExecutionResult::Parked(execution) => {
            vm.discard_parked_execution(&execution);
            Err(WinedroidError::new(
                "OnLongClickListener.onLongClick parked without a guest-thread scheduler",
            ))
        }
        other => Err(WinedroidError::new(format!(
            "OnLongClickListener.onLongClick did not return boolean\nresult: {other}"
        ))),
    }
}

// cite: frameworks-base ViewGroup.java#dispatchHoverEvent
// cite: frameworks-base View.java#dispatchHoverEvent, onHoverEvent
pub(crate) fn dispatch_view_hover_event(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };

    if let Some(handled) = execute_guest_motion_bool_method(
        vm,
        view,
        class_descriptor,
        "dispatchHoverEvent",
        event,
        depth,
    )? {
        return Ok(handled);
    }

    dispatch_view_hover_event_default(vm, view, event, depth)
}

// cite: frameworks-base ViewGroup.java#dispatchHoverEvent
// cite: frameworks-base View.java#dispatchHoverEvent
pub(crate) fn dispatch_view_hover_event_default(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };

    let children = vm
        .framework()
        .view
        .borrow()
        .view_group_children
        .get(&map_identity_key(view))
        .cloned()
        .unwrap_or_default();
    for child in children.iter().rev() {
        let (inside, off_x, off_y) = child_contains_event_point(vm, child, event);
        if !inside {
            continue;
        }
        if off_x != 0.0 || off_y != 0.0 {
            let _ = update_motion_event_data(vm, event, |d| {
                d.x_offset -= off_x;
                d.y_offset -= off_y;
            });
        }
        let child_handled = dispatch_view_hover_event(vm, child, event, depth + 1)?;
        if off_x != 0.0 || off_y != 0.0 {
            let _ = update_motion_event_data(vm, event, |d| {
                d.x_offset += off_x;
                d.y_offset += off_y;
            });
        }
        if child_handled != 0 {
            return Ok(1);
        }
    }

    if execute_view_motion_listener(
        vm,
        view,
        &view_field("onHoverListener", "Landroid/view/View$OnHoverListener;"),
        "onHover",
        event,
        depth,
    )? != 0
    {
        return Ok(1);
    }

    if let Some(handled) =
        execute_guest_motion_bool_method(vm, view, class_descriptor, "onHoverEvent", event, depth)?
    {
        return Ok(handled);
    }

    Ok(0)
}

// cite: frameworks-base ViewGroup.java#dispatchGenericMotionEvent
// cite: frameworks-base View.java#dispatchGenericMotionEvent, onGenericMotionEvent
pub(crate) fn dispatch_view_generic_motion_event(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };

    if let Some(handled) = execute_guest_motion_bool_method(
        vm,
        view,
        class_descriptor,
        "dispatchGenericMotionEvent",
        event,
        depth,
    )? {
        return Ok(handled);
    }

    dispatch_view_generic_motion_event_default(vm, view, event, depth)
}

// cite: frameworks-base ViewGroup.java#dispatchGenericMotionEvent
// cite: frameworks-base View.java#dispatchGenericMotionEvent
pub(crate) fn dispatch_view_generic_motion_event_default(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
    depth: usize,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };

    let children = vm
        .framework()
        .view
        .borrow()
        .view_group_children
        .get(&map_identity_key(view))
        .cloned()
        .unwrap_or_default();
    for child in children.iter().rev() {
        let (inside, off_x, off_y) = child_contains_event_point(vm, child, event);
        if !inside {
            continue;
        }
        if off_x != 0.0 || off_y != 0.0 {
            let _ = update_motion_event_data(vm, event, |d| {
                d.x_offset -= off_x;
                d.y_offset -= off_y;
            });
        }
        let child_handled = dispatch_view_generic_motion_event(vm, child, event, depth + 1)?;
        if off_x != 0.0 || off_y != 0.0 {
            let _ = update_motion_event_data(vm, event, |d| {
                d.x_offset += off_x;
                d.y_offset += off_y;
            });
        }
        if child_handled != 0 {
            return Ok(1);
        }
    }

    if execute_view_motion_listener(
        vm,
        view,
        &view_field(
            "onGenericMotionListener",
            "Landroid/view/View$OnGenericMotionListener;",
        ),
        "onGenericMotion",
        event,
        depth,
    )? != 0
    {
        return Ok(1);
    }

    if let Some(handled) = execute_guest_motion_bool_method(
        vm,
        view,
        class_descriptor,
        "onGenericMotionEvent",
        event,
        depth,
    )? {
        return Ok(handled);
    }

    builtin_view_on_generic_motion_event(vm, view, event)
}

// cite: frameworks-base ScrollView.java#onGenericMotionEvent
pub(crate) fn builtin_view_on_generic_motion_event(
    vm: &dyn FrameworkVm,
    view: &DexValue,
    event: &DexValue,
) -> Result<i32> {
    let Some(class_descriptor) = value_class_descriptor(view) else {
        return Ok(0);
    };
    if vm.descriptor_matches_type(class_descriptor, "Landroid/widget/ScrollView;")
        || vm.descriptor_matches_type(class_descriptor, "Landroid/widget/HorizontalScrollView;")
    {
        if let Some(data) = read_motion_event_data(vm, event) {
            if (data.action & ACTION_MASK) == ACTION_SCROLL {
                if let Some(primary) = data.pointers.first() {
                    let dx = (-primary.hscroll * 64.0).round() as i32;
                    let dy = (-primary.vscroll * 64.0).round() as i32;
                    if dx != 0 || dy != 0 {
                        let key = map_identity_key(view);
                        let mut input = vm.framework().input.borrow_mut();
                        let entry = input.view_scroll_offsets.entry(key).or_insert((0, 0));
                        entry.0 = entry.0.saturating_add(dx).max(0);
                        entry.1 = entry.1.saturating_add(dy).max(0);
                        vm.framework().view.borrow_mut().request_draw_traversal();
                        return Ok(1);
                    }
                }
            }
        }
    }

    Ok(0)
}
