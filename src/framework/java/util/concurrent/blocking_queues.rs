use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: libcore PriorityBlockingQueue.java#PriorityBlockingQueue
// cite: libcore LinkedBlockingQueue.java#LinkedBlockingQueue
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/PriorityBlockingQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: queue_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: queue_init,
            },
            MethodSpec {
                name: "add",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "offer",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "poll",
                proto: "()Ljava/lang/Object;",
                handler: queue_poll,
            },
            MethodSpec {
                name: "peek",
                proto: "()Ljava/lang/Object;",
                handler: queue_peek,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: queue_size,
            },
            MethodSpec {
                name: "isEmpty",
                proto: "()Z",
                handler: queue_is_empty,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/LinkedBlockingQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: queue_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: queue_init,
            },
            MethodSpec {
                name: "add",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "offer",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "put",
                proto: "(Ljava/lang/Object;)V",
                handler: queue_put,
            },
            MethodSpec {
                name: "poll",
                proto: "()Ljava/lang/Object;",
                handler: queue_poll,
            },
            MethodSpec {
                name: "peek",
                proto: "()Ljava/lang/Object;",
                handler: queue_peek,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: queue_size,
            },
            MethodSpec {
                name: "isEmpty",
                proto: "()Z",
                handler: queue_is_empty,
            },
        ],
    },
];

fn queue_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.collections_mut().list_entries.entry(key).or_default();
    Ok(Some(DexExecutionResult::Void))
}

fn queue_add(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, item]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let item = item.clone();
    call.collections_mut()
        .list_entries
        .entry(key)
        .or_default()
        .push(item);
    Ok(Some(DexExecutionResult::Int(1)))
}

fn queue_put(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let _ = queue_add(call)?;
    Ok(Some(DexExecutionResult::Void))
}

fn queue_poll(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let item = call
        .collections_mut()
        .list_entries
        .get_mut(&key)
        .and_then(|v| {
            if v.is_empty() {
                None
            } else {
                Some(v.remove(0))
            }
        })
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(item)))
}

fn queue_peek(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let item = call
        .collections()
        .list_entries
        .get(&key)
        .and_then(|v| v.first().cloned())
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(item)))
}

fn queue_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let len = call
        .collections()
        .list_entries
        .get(&key)
        .map_or(0, Vec::len) as i32;
    Ok(Some(DexExecutionResult::Int(len)))
}

fn queue_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let empty = call
        .collections()
        .list_entries
        .get(&key)
        .is_none_or(Vec::is_empty);
    Ok(Some(DexExecutionResult::Int(i32::from(empty))))
}
