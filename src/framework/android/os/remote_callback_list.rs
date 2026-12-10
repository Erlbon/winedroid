use std::rc::Rc;

use crate::dex::{DexFieldId, DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::RemoteCallbackListEntry;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base RemoteCallbackList.java#RemoteCallbackList, register, unregister, kill, onCallbackDied, beginBroadcast, getBroadcastItem, getBroadcastCookie, finishBroadcast, getRegisteredCallbackCount, getRegisteredCallbackItem, getRegisteredCallbackCookie
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/os/RemoteCallbackList;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: rcl_init,
        },
        MethodSpec {
            name: "register",
            proto: "(Landroid/os/IInterface;)Z",
            handler: rcl_register,
        },
        MethodSpec {
            name: "register",
            proto: "(Landroid/os/IInterface;Ljava/lang/Object;)Z",
            handler: rcl_register_with_cookie,
        },
        MethodSpec {
            name: "unregister",
            proto: "(Landroid/os/IInterface;)Z",
            handler: rcl_unregister,
        },
        MethodSpec {
            name: "kill",
            proto: "()V",
            handler: rcl_kill,
        },
        MethodSpec {
            name: "onCallbackDied",
            proto: "(Landroid/os/IInterface;)V",
            handler: rcl_on_callback_died,
        },
        MethodSpec {
            name: "onCallbackDied",
            proto: "(Landroid/os/IInterface;Ljava/lang/Object;)V",
            handler: rcl_on_callback_died,
        },
        MethodSpec {
            name: "beginBroadcast",
            proto: "()I",
            handler: rcl_begin_broadcast,
        },
        MethodSpec {
            name: "getBroadcastItem",
            proto: "(I)Landroid/os/IInterface;",
            handler: rcl_get_broadcast_item,
        },
        MethodSpec {
            name: "getBroadcastCookie",
            proto: "(I)Ljava/lang/Object;",
            handler: rcl_get_broadcast_cookie,
        },
        MethodSpec {
            name: "finishBroadcast",
            proto: "()V",
            handler: rcl_finish_broadcast,
        },
        MethodSpec {
            name: "getRegisteredCallbackCount",
            proto: "()I",
            handler: rcl_get_registered_count,
        },
        MethodSpec {
            name: "getRegisteredCallbackItem",
            proto: "(I)Landroid/os/IInterface;",
            handler: rcl_get_registered_item,
        },
        MethodSpec {
            name: "getRegisteredCallbackCookie",
            proto: "(I)Ljava/lang/Object;",
            handler: rcl_get_registered_cookie,
        },
    ],
}];

fn throw_exception(
    call: &FrameworkCall<'_>,
    descriptor: &str,
    message: &str,
) -> DexExecutionResult {
    let ex = call.alloc_object(descriptor);
    let _ = call.write_field(
        &ex,
        &DexFieldId {
            class_descriptor: "Ljava/lang/Throwable;".to_owned(),
            name: "detailMessage".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
        },
        DexValue::String(Rc::from(message)),
    );
    DexExecutionResult::Throw(ex)
}

fn callback_binder_key(call: &mut FrameworkCall<'_>, callback: &DexValue) -> Result<String> {
    if let Some(class_descriptor) = call.value_class_descriptor(callback).map(str::to_owned) {
        let as_binder = DexMethodId {
            class_descriptor: class_descriptor.clone(),
            name: "asBinder".to_owned(),
            proto: DexProto {
                shorty: "L".to_owned(),
                return_type: "Landroid/os/IBinder;".to_owned(),
                parameters: Vec::new(),
            },
        };
        if let Some(resolved) = call
            .vm()
            .resolve_exact_method_in_class_hierarchy(&class_descriptor, &as_binder)?
        {
            if let DexExecutionResult::Value(binder) = call.vm().execute_method(
                None,
                &resolved,
                Some(&[callback.clone()]),
                call.depth() + 1,
            )? {
                if !matches!(binder, DexValue::Null) {
                    return Ok(call.value_identity_key(&binder));
                }
            }
        }
    }
    Ok(call.value_identity_key(callback))
}

// cite: frameworks-base RemoteCallbackList.java#RemoteCallbackList
fn rcl_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.app_mut()
        .remote_callback_lists
        .insert(key, RemoteCallbackListEntry::default());
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteCallbackList.java#register
fn rcl_register(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, callback]) = call.args() else {
        return Ok(None);
    };
    register_impl(call, receiver.clone(), callback.clone(), DexValue::Null)
}

// cite: frameworks-base RemoteCallbackList.java#register
fn rcl_register_with_cookie(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, callback, cookie]) = call.args() else {
        return Ok(None);
    };
    register_impl(call, receiver.clone(), callback.clone(), cookie.clone())
}

fn register_impl(
    call: &mut FrameworkCall<'_>,
    receiver: DexValue,
    callback: DexValue,
    cookie: DexValue,
) -> Result<Option<DexExecutionResult>> {
    if matches!(callback, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "callback must not be null",
        )));
    }
    let binder_key = callback_binder_key(call, &callback)?;
    let list_key = call.value_identity_key(&receiver);
    let mut app = call.app_mut();
    let entry = app.remote_callback_lists.entry(list_key).or_default();
    if entry.killed {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    entry.callbacks.retain(|(bk, _, _)| bk != &binder_key);
    entry.callbacks.push((binder_key, callback, cookie));
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base RemoteCallbackList.java#unregister
fn rcl_unregister(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, callback]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let callback = callback.clone();
    if matches!(callback, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "callback must not be null",
        )));
    }
    let binder_key = callback_binder_key(call, &callback)?;
    let list_key = call.value_identity_key(&receiver);
    let mut app = call.app_mut();
    let Some(entry) = app.remote_callback_lists.get_mut(&list_key) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let before = entry.callbacks.len();
    entry.callbacks.retain(|(bk, _, _)| bk != &binder_key);
    Ok(Some(DexExecutionResult::Int(i32::from(
        entry.callbacks.len() < before,
    ))))
}

// cite: frameworks-base RemoteCallbackList.java#kill
fn rcl_kill(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let mut app = call.app_mut();
    let entry = app.remote_callback_lists.entry(list_key).or_default();
    entry.callbacks.clear();
    entry.killed = true;
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteCallbackList.java#onCallbackDied
fn rcl_on_callback_died(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteCallbackList.java#beginBroadcast
fn rcl_begin_broadcast(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let mut app = call.app_mut();
    let entry = app.remote_callback_lists.entry(list_key).or_default();
    if entry.active_broadcast.is_some() {
        drop(app);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "beginBroadcast() called while already in a broadcast",
        )));
    }
    let snapshot: Vec<(DexValue, DexValue)> = entry
        .callbacks
        .iter()
        .map(|(_, cb, cookie)| (cb.clone(), cookie.clone()))
        .collect();
    let count = snapshot.len() as i32;
    entry.active_broadcast = Some(snapshot);
    Ok(Some(DexExecutionResult::Int(count)))
}

// cite: frameworks-base RemoteCallbackList.java#getBroadcastItem
fn rcl_get_broadcast_item(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let app = call.app();
    let item = app
        .remote_callback_lists
        .get(&list_key)
        .and_then(|e| e.active_broadcast.as_ref())
        .and_then(|b| usize::try_from(*index).ok().and_then(|i| b.get(i)))
        .map(|(cb, _)| cb.clone());
    match item {
        Some(cb) => Ok(Some(DexExecutionResult::Value(cb))),
        None => {
            drop(app);
            Ok(Some(throw_exception(
                call,
                "Ljava/lang/IndexOutOfBoundsException;",
                "invalid broadcast item index",
            )))
        }
    }
}

// cite: frameworks-base RemoteCallbackList.java#getBroadcastCookie
fn rcl_get_broadcast_cookie(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let app = call.app();
    let item = app
        .remote_callback_lists
        .get(&list_key)
        .and_then(|e| e.active_broadcast.as_ref())
        .and_then(|b| usize::try_from(*index).ok().and_then(|i| b.get(i)))
        .map(|(_, cookie)| cookie.clone());
    match item {
        Some(cookie) => Ok(Some(DexExecutionResult::Value(cookie))),
        None => {
            drop(app);
            Ok(Some(throw_exception(
                call,
                "Ljava/lang/IndexOutOfBoundsException;",
                "invalid broadcast cookie index",
            )))
        }
    }
}

// cite: frameworks-base RemoteCallbackList.java#finishBroadcast
fn rcl_finish_broadcast(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let mut app = call.app_mut();
    let Some(entry) = app.remote_callback_lists.get_mut(&list_key) else {
        drop(app);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "finishBroadcast() called outside of a broadcast",
        )));
    };
    if entry.active_broadcast.is_none() {
        drop(app);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "finishBroadcast() called outside of a broadcast",
        )));
    }
    entry.active_broadcast = None;
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteCallbackList.java#getRegisteredCallbackCount
fn rcl_get_registered_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let count = call
        .app()
        .remote_callback_lists
        .get(&list_key)
        .map_or(0, |e| e.callbacks.len() as i32);
    Ok(Some(DexExecutionResult::Int(count)))
}

// cite: frameworks-base RemoteCallbackList.java#getRegisteredCallbackItem
fn rcl_get_registered_item(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let app = call.app();
    let item = app
        .remote_callback_lists
        .get(&list_key)
        .and_then(|e| {
            usize::try_from(*index)
                .ok()
                .and_then(|i| e.callbacks.get(i))
        })
        .map(|(_, cb, _)| cb.clone());
    match item {
        Some(cb) => Ok(Some(DexExecutionResult::Value(cb))),
        None => {
            drop(app);
            Ok(Some(throw_exception(
                call,
                "Ljava/lang/IndexOutOfBoundsException;",
                "invalid registered callback index",
            )))
        }
    }
}

// cite: frameworks-base RemoteCallbackList.java#getRegisteredCallbackCookie
fn rcl_get_registered_cookie(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let list_key = call.value_identity_key(receiver);
    let app = call.app();
    let item = app
        .remote_callback_lists
        .get(&list_key)
        .and_then(|e| {
            usize::try_from(*index)
                .ok()
                .and_then(|i| e.callbacks.get(i))
        })
        .map(|(_, _, cookie)| cookie.clone());
    match item {
        Some(cookie) => Ok(Some(DexExecutionResult::Value(cookie))),
        None => {
            drop(app);
            Ok(Some(throw_exception(
                call,
                "Ljava/lang/IndexOutOfBoundsException;",
                "invalid registered callback cookie index",
            )))
        }
    }
}
