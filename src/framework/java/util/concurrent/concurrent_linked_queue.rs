use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: libcore ConcurrentLinkedQueue.java#ConcurrentLinkedQueue
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Ljava/util/concurrent/ConcurrentLinkedQueue;",
    superclass: Some("Ljava/util/AbstractQueue;"),
    interfaces: &["Ljava/util/Queue;", "Ljava/io/Serializable;"],
    modifiers: ACC_PUBLIC,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: libcore ConcurrentLinkedQueue.java#ConcurrentLinkedQueue
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: clq_init,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/util/Collection;)V",
            handler: clq_init_from_collection,
        },
        // cite: libcore ConcurrentLinkedQueue.java#offer, add
        MethodSpec {
            name: "offer",
            proto: "(Ljava/lang/Object;)Z",
            handler: clq_offer,
        },
        MethodSpec {
            name: "add",
            proto: "(Ljava/lang/Object;)Z",
            handler: clq_offer,
        },
        // cite: libcore ConcurrentLinkedQueue.java#poll, peek
        MethodSpec {
            name: "poll",
            proto: "()Ljava/lang/Object;",
            handler: clq_poll,
        },
        MethodSpec {
            name: "peek",
            proto: "()Ljava/lang/Object;",
            handler: clq_peek,
        },
        // cite: libcore ConcurrentLinkedQueue.java#isEmpty, size
        MethodSpec {
            name: "isEmpty",
            proto: "()Z",
            handler: clq_is_empty,
        },
        MethodSpec {
            name: "size",
            proto: "()I",
            handler: clq_size,
        },
        // cite: libcore ConcurrentLinkedQueue.java#contains, remove, clear, addAll
        MethodSpec {
            name: "contains",
            proto: "(Ljava/lang/Object;)Z",
            handler: clq_contains,
        },
        MethodSpec {
            name: "remove",
            proto: "(Ljava/lang/Object;)Z",
            handler: clq_remove,
        },
        MethodSpec {
            name: "clear",
            proto: "()V",
            handler: clq_clear,
        },
        MethodSpec {
            name: "addAll",
            proto: "(Ljava/util/Collection;)Z",
            handler: clq_add_all,
        },
        // cite: libcore ConcurrentLinkedQueue.java#iterator, toArray
        MethodSpec {
            name: "iterator",
            proto: "()Ljava/util/Iterator;",
            handler: clq_iterator,
        },
        MethodSpec {
            name: "toArray",
            proto: "()[Ljava/lang/Object;",
            handler: clq_to_object_array,
        },
        MethodSpec {
            name: "toArray",
            proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
            handler: clq_to_typed_array,
        },
    ],
}];

fn clq_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.collections_mut().list_entries.entry(key).or_default();
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore ConcurrentLinkedQueue.java#ConcurrentLinkedQueue
fn clq_init_from_collection(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, source]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let source = source.clone();
    if matches!(source, DexValue::Null) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let values = call
        .vm()
        .collection_values_by_contract(&source, call.depth() + 1)?;
    if values.iter().any(|v| matches!(v, DexValue::Null)) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let key = call.value_identity_key(&receiver);
    call.collections_mut().list_entries.insert(key, values);
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore ConcurrentLinkedQueue.java#offer, add
fn clq_offer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, item]) = call.args() else {
        return Ok(None);
    };
    if matches!(item, DexValue::Null) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let key = call.value_identity_key(receiver);
    let item = item.clone();
    call.collections_mut()
        .list_entries
        .entry(key)
        .or_default()
        .push(item);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: libcore ConcurrentLinkedQueue.java#poll
fn clq_poll(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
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

// cite: libcore ConcurrentLinkedQueue.java#peek
fn clq_peek(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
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

// cite: libcore ConcurrentLinkedQueue.java#isEmpty
fn clq_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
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

// cite: libcore ConcurrentLinkedQueue.java#size
fn clq_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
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

// cite: libcore ConcurrentLinkedQueue.java#contains
fn clq_contains(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if matches!(invocation.arguments.get(1), Some(DexValue::Null)) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    Ok(Some(DexExecutionResult::Int(
        call.vm()
            .java_collection_contains_value(invocation, call.depth() + 1)?,
    )))
}

// cite: libcore ConcurrentLinkedQueue.java#remove
fn clq_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if matches!(invocation.arguments.get(1), Some(DexValue::Null)) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    Ok(Some(DexExecutionResult::Int(
        call.vm()
            .java_remove_collection_value(invocation, call.depth() + 1)?,
    )))
}

// cite: libcore ConcurrentLinkedQueue.java#clear
fn clq_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entries) = call.collections_mut().list_entries.get_mut(&key) {
        entries.clear();
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore ConcurrentLinkedQueue.java#addAll
fn clq_add_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, source]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let source = source.clone();
    if matches!(source, DexValue::Null) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let receiver_key = call.value_identity_key(&receiver);
    let source_key = call.value_identity_key(&source);
    if receiver_key == source_key {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let values = call
        .vm()
        .collection_values_by_contract(&source, call.depth() + 1)?;
    if values.iter().any(|v| matches!(v, DexValue::Null)) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let modified = !values.is_empty();
    call.collections_mut()
        .list_entries
        .entry(receiver_key)
        .or_default()
        .extend(values);
    Ok(Some(DexExecutionResult::Int(i32::from(modified))))
}

// cite: libcore ConcurrentLinkedQueue.java#iterator
fn clq_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .list_iterator(invocation)
        .map(DexExecutionResult::Value))
}

// cite: libcore ConcurrentLinkedQueue.java#toArray
fn clq_to_object_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let values = call
        .collections()
        .list_entries
        .get(&key)
        .cloned()
        .unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(
        call.alloc_filled_array("[Ljava/lang/Object;", values),
    )))
}

// cite: libcore ConcurrentLinkedQueue.java#toArray
fn clq_to_typed_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if matches!(invocation.arguments.get(1), Some(DexValue::Null)) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    Ok(call
        .vm()
        .array_list_to_array(invocation)
        .map(DexExecutionResult::Value))
}
