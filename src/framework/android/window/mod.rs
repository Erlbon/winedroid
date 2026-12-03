use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::helpers::map_identity_key;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT,
    ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC,
};
use crate::window_manager::{BACK_PRIORITY_DEFAULT, BACK_PRIORITY_OVERLAY, BACK_PRIORITY_SYSTEM};

pub(crate) const WINDOW_BACK_DISPATCHER_PREFIX: &str =
    "Landroid/window/WindowOnBackInvokedDispatcher;:window/";

pub(crate) fn window_back_dispatcher_ref(window_key: &str) -> DexValue {
    DexValue::Reference(Rc::from(format!(
        "{WINDOW_BACK_DISPATCHER_PREFIX}{window_key}"
    )))
}

pub(crate) fn window_key_from_dispatcher(dispatcher: &DexValue) -> Option<&str> {
    match dispatcher {
        DexValue::Reference(r) => r.strip_prefix(WINDOW_BACK_DISPATCHER_PREFIX),
        _ => None,
    }
}

// cite: frameworks-base OnBackInvokedDispatcher.java#OnBackInvokedDispatcher, PRIORITY_OVERLAY, PRIORITY_DEFAULT, PRIORITY_SYSTEM
// cite: frameworks-base WindowOnBackInvokedDispatcher.java#WindowOnBackInvokedDispatcher, registerOnBackInvokedCallback, unregisterOnBackInvokedCallback, getTopCallback
// cite: frameworks-base OnBackInvokedCallback.java#OnBackInvokedCallback
// cite: frameworks-base OnBackAnimationCallback.java#OnBackAnimationCallback, onBackStarted, onBackProgressed, onBackCancelled
// cite: frameworks-base BackEvent.java#BackEvent, EDGE_LEFT, EDGE_RIGHT, getTouchX, getTouchY, getProgress, getSwipeEdge
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/window/BackEvent;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base BackEvent.java#EDGE_LEFT, EDGE_RIGHT
            StaticFieldSpec {
                name: "EDGE_LEFT",
                type_descriptor: "I",
                value: StaticFieldValue::Int(0),
            },
            StaticFieldSpec {
                name: "EDGE_RIGHT",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BackEvent.java#BackEvent
            MethodSpec {
                name: "<init>",
                proto: "(FFFI)V",
                handler: back_event_init,
            },
            // cite: frameworks-base BackEvent.java#getTouchX, getTouchY, getProgress, getSwipeEdge
            MethodSpec {
                name: "getTouchX",
                proto: "()F",
                handler: back_event_get_float,
            },
            MethodSpec {
                name: "getTouchY",
                proto: "()F",
                handler: back_event_get_float,
            },
            MethodSpec {
                name: "getProgress",
                proto: "()F",
                handler: back_event_get_float,
            },
            MethodSpec {
                name: "getSwipeEdge",
                proto: "()I",
                handler: back_event_get_swipe_edge,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/window/OnBackInvokedCallback;",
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
        descriptor: "Landroid/window/OnBackAnimationCallback;",
        superclass: None,
        interfaces: &["Landroid/window/OnBackInvokedCallback;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base OnBackAnimationCallback.java#onBackStarted, onBackProgressed, onBackCancelled
            MethodSpec {
                name: "onBackStarted",
                proto: "(Landroid/window/BackEvent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onBackProgressed",
                proto: "(Landroid/window/BackEvent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onBackCancelled",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/window/OnBackInvokedDispatcher;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base OnBackInvokedDispatcher.java#PRIORITY_OVERLAY, PRIORITY_DEFAULT, PRIORITY_SYSTEM
            StaticFieldSpec {
                name: "PRIORITY_OVERLAY",
                type_descriptor: "I",
                value: StaticFieldValue::Int(BACK_PRIORITY_OVERLAY),
            },
            StaticFieldSpec {
                name: "PRIORITY_DEFAULT",
                type_descriptor: "I",
                value: StaticFieldValue::Int(BACK_PRIORITY_DEFAULT),
            },
            StaticFieldSpec {
                name: "PRIORITY_SYSTEM",
                type_descriptor: "I",
                value: StaticFieldValue::Int(BACK_PRIORITY_SYSTEM),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowOnBackInvokedDispatcher.java#registerOnBackInvokedCallback, registerOnBackInvokedCallbackUnchecked
            MethodSpec {
                name: "registerOnBackInvokedCallback",
                proto: "(ILandroid/window/OnBackInvokedCallback;)V",
                handler: register_callback,
            },
            // cite: frameworks-base WindowOnBackInvokedDispatcher.java#unregisterOnBackInvokedCallback
            MethodSpec {
                name: "unregisterOnBackInvokedCallback",
                proto: "(Landroid/window/OnBackInvokedCallback;)V",
                handler: unregister_callback,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/window/WindowOnBackInvokedDispatcher;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/window/OnBackInvokedDispatcher;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowOnBackInvokedDispatcher.java#registerOnBackInvokedCallback, unregisterOnBackInvokedCallback, getTopCallback
            MethodSpec {
                name: "registerOnBackInvokedCallback",
                proto: "(ILandroid/window/OnBackInvokedCallback;)V",
                handler: register_callback,
            },
            MethodSpec {
                name: "unregisterOnBackInvokedCallback",
                proto: "(Landroid/window/OnBackInvokedCallback;)V",
                handler: unregister_callback,
            },
            MethodSpec {
                name: "getTopCallback",
                proto: "()Landroid/window/OnBackInvokedCallback;",
                handler: get_top_callback,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn back_event_field(name: &str, ty: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/window/BackEvent;".to_owned(),
        type_descriptor: ty.to_owned(),
        name: name.to_owned(),
    }
}

fn arg_f32(value: &DexValue) -> Option<f32> {
    match value {
        DexValue::Float(v) => Some(*v),
        DexValue::Int(bits) => Some(f32::from_bits(*bits as u32)),
        _ => None,
    }
}

fn back_event_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 5 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    if let (Some(tx), Some(ty), Some(progress), DexValue::Int(edge)) = (
        arg_f32(&args[1]),
        arg_f32(&args[2]),
        arg_f32(&args[3]),
        &args[4],
    ) {
        call.vm().write_stored_instance_field(
            &args[0],
            &back_event_field("mTouchX", "F"),
            DexValue::Float(tx),
        );
        call.vm().write_stored_instance_field(
            &args[0],
            &back_event_field("mTouchY", "F"),
            DexValue::Float(ty),
        );
        call.vm().write_stored_instance_field(
            &args[0],
            &back_event_field("mProgress", "F"),
            DexValue::Float(progress),
        );
        call.vm().write_stored_instance_field(
            &args[0],
            &back_event_field("mSwipeEdge", "I"),
            DexValue::Int(*edge),
        );
    }
    Ok(Some(DexExecutionResult::Void))
}

fn back_event_get_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let field_name = match call.method().name.as_str() {
        "getTouchX" => "mTouchX",
        "getTouchY" => "mTouchY",
        "getProgress" => "mProgress",
        _ => return Ok(None),
    };
    let val = call
        .args()
        .and_then(|a| a.first())
        .and_then(|r| {
            call.vm()
                .read_stored_instance_field(r, &back_event_field(field_name, "F"))
        })
        .and_then(|v| match v {
            DexValue::Float(f) => Some(f),
            _ => None,
        })
        .unwrap_or(0.0);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(val))))
}

fn back_event_get_swipe_edge(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let edge = call
        .args()
        .and_then(|a| a.first())
        .and_then(|r| {
            call.vm()
                .read_stored_instance_field(r, &back_event_field("mSwipeEdge", "I"))
        })
        .and_then(|v| match v {
            DexValue::Int(i) => Some(i),
            _ => None,
        })
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(edge)))
}

fn register_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 3 {
        return Ok(None);
    }
    let DexValue::Int(priority) = invocation.arguments[1] else {
        return Ok(None);
    };
    let callback = invocation.arguments[2].clone();
    if let Some(window_key) = window_key_from_dispatcher(&invocation.arguments[0]) {
        call.vm()
            .framework()
            .window
            .borrow_mut()
            .register_back_callback(window_key, priority, callback);
    } else {
        let mut ws = call.vm().framework().window.borrow_mut();
        if let Some(top_key) = ws.top_focusable_window().map(|w| w.key.clone()) {
            ws.register_back_callback(&top_key, priority, callback);
        }
    }
    Ok(call
        .vm()
        .register_on_back_invoked_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn unregister_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 2 {
        return Ok(None);
    }
    let callback = &invocation.arguments[1];
    if let Some(window_key) = window_key_from_dispatcher(&invocation.arguments[0]) {
        call.vm()
            .framework()
            .window
            .borrow_mut()
            .unregister_back_callback(window_key, callback);
    } else {
        let keys: Vec<String> = call
            .vm()
            .framework()
            .window
            .borrow()
            .windows
            .iter()
            .map(|w| w.key.clone())
            .collect();
        let mut ws = call.vm().framework().window.borrow_mut();
        for key in keys {
            ws.unregister_back_callback(&key, callback);
        }
    }
    Ok(call
        .vm()
        .unregister_on_back_invoked_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_top_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    if let Some(window_key) = window_key_from_dispatcher(receiver) {
        let top = call
            .vm()
            .framework()
            .window
            .borrow()
            .top_back_callback_for_window(window_key)
            .unwrap_or(DexValue::Null);
        return Ok(Some(DexExecutionResult::Value(top)));
    }
    let key = map_identity_key(receiver);
    let view = call.vm().framework().view.borrow();
    let top = view
        .back_invoked_callbacks
        .get(&key)
        .and_then(|list| {
            let mut best_priority = i32::MIN;
            let mut best = None;
            for (prio, cb) in list {
                if *prio >= best_priority {
                    best_priority = *prio;
                    best = Some(cb.clone());
                }
            }
            best
        })
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(top)))
}
