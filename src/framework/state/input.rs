use std::collections::HashMap;

use crate::dex_interpreter::DexValue;
use crate::input::HostCursorKind;

use super::ObjectMap;

// cite: frameworks-base MotionEvent.java#PointerCoords, PointerProperties
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MotionPointerSample {
    pub(crate) pointer_id: i32,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) raw_x: f32,
    pub(crate) raw_y: f32,
    pub(crate) pressure: f32,
    pub(crate) size: f32,
    pub(crate) tool_type: i32,
    pub(crate) vscroll: f32,
    pub(crate) hscroll: f32,
}

// cite: frameworks-base MotionEvent.java#MotionEvent
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MotionEventData {
    pub(crate) action: i32,
    pub(crate) down_time: i64,
    pub(crate) event_time: i64,
    pub(crate) source: i32,
    pub(crate) device_id: i32,
    pub(crate) meta_state: i32,
    pub(crate) button_state: i32,
    pub(crate) edge_flags: i32,
    pub(crate) flags: i32,
    pub(crate) x_offset: f32,
    pub(crate) y_offset: f32,
    pub(crate) pointers: Vec<MotionPointerSample>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct VelocitySample {
    pub(crate) time_ms: i64,
    pub(crate) x: f32,
    pub(crate) y: f32,
}

// cite: frameworks-base VelocityTracker.java#VelocityTracker
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct VelocityTrackerData {
    pub(crate) samples: HashMap<i32, Vec<VelocitySample>>,
    pub(crate) velocities: HashMap<i32, (f32, f32)>,
}

// cite: frameworks-base GestureDetector.java#GestureDetector
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GestureDetectorData {
    pub(crate) listener: DexValue,
    pub(crate) double_tap_listener: Option<DexValue>,
    pub(crate) context_click_listener: Option<DexValue>,
    pub(crate) longpress_enabled: bool,
    pub(crate) down_x: f32,
    pub(crate) down_y: f32,
    pub(crate) last_x: f32,
    pub(crate) last_y: f32,
    pub(crate) down_time: i64,
    pub(crate) in_tap_region: bool,
    pub(crate) always_in_tap_region: bool,
    pub(crate) in_long_press: bool,
    pub(crate) is_double_tapping: bool,
    pub(crate) last_up_time: i64,
    pub(crate) last_down_x: f32,
    pub(crate) last_down_y: f32,
    pub(crate) down_event: Option<DexValue>,
    pub(crate) velocity_samples: Vec<VelocitySample>,
}

// cite: frameworks-base ScaleGestureDetector.java#ScaleGestureDetector
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ScaleGestureDetectorData {
    pub(crate) listener: DexValue,
    pub(crate) in_progress: bool,
    pub(crate) quick_scale_enabled: bool,
    pub(crate) focus_x: f32,
    pub(crate) focus_y: f32,
    pub(crate) curr_span: f32,
    pub(crate) prev_span: f32,
    pub(crate) curr_span_x: f32,
    pub(crate) curr_span_y: f32,
    pub(crate) prev_span_x: f32,
    pub(crate) prev_span_y: f32,
    pub(crate) curr_time: i64,
    pub(crate) prev_time: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScrollerMode {
    Scroll,
    Fling,
}

// cite: frameworks-base Scroller.java#Scroller
// cite: frameworks-base OverScroller.java#OverScroller
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ScrollerData {
    pub(crate) start_x: i32,
    pub(crate) start_y: i32,
    pub(crate) final_x: i32,
    pub(crate) final_y: i32,
    pub(crate) curr_x: i32,
    pub(crate) curr_y: i32,
    pub(crate) start_time: i64,
    pub(crate) duration: i64,
    pub(crate) finished: bool,
    pub(crate) mode: ScrollerMode,
    pub(crate) velocity_x: f32,
    pub(crate) velocity_y: f32,
    pub(crate) friction: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ActivePointer {
    pub(crate) pointer_id: i32,
    pub(crate) screen_x: f32,
    pub(crate) screen_y: f32,
    pub(crate) tool_type: i32,
}

pub(crate) struct InputState {
    pub(crate) active_pointers: Vec<ActivePointer>,
    pub(crate) gesture_down_time: i64,
    pub(crate) captured_window_id: Option<u64>,
    pub(crate) captured_window_key: Option<String>,
    pub(crate) captured_window_origin: (i32, i32),
    pub(crate) captured_root_view: Option<DexValue>,
    pub(crate) hover_window_id: Option<u64>,
    pub(crate) hover_window_key: Option<String>,
    pub(crate) active_cursor: HostCursorKind,
    pub(crate) motion_events: ObjectMap<MotionEventData>,
    pub(crate) velocity_trackers: ObjectMap<VelocityTrackerData>,
    pub(crate) gesture_detectors: ObjectMap<GestureDetectorData>,
    pub(crate) scale_gesture_detectors: ObjectMap<ScaleGestureDetectorData>,
    pub(crate) scrollers: ObjectMap<ScrollerData>,
    pub(crate) view_scroll_offsets: ObjectMap<(i32, i32)>,
}

impl InputState {
    pub(crate) fn new() -> Self {
        Self {
            active_pointers: Vec::new(),
            gesture_down_time: 0,
            captured_window_id: None,
            captured_window_key: None,
            captured_window_origin: (0, 0),
            captured_root_view: None,
            hover_window_id: None,
            hover_window_key: None,
            active_cursor: HostCursorKind::Default,
            motion_events: ObjectMap::default(),
            velocity_trackers: ObjectMap::default(),
            gesture_detectors: ObjectMap::default(),
            scale_gesture_detectors: ObjectMap::default(),
            scrollers: ObjectMap::default(),
            view_scroll_offsets: ObjectMap::default(),
        }
    }

    pub(crate) fn clear_pointer_capture(&mut self) {
        self.active_pointers.clear();
        self.captured_window_id = None;
        self.captured_window_key = None;
        self.captured_window_origin = (0, 0);
        self.captured_root_view = None;
    }
}
