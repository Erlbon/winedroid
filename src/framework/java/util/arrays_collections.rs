use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

const ARRAYS_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "asList",
        proto: "([Ljava/lang/Object;)Ljava/util/List;",
        handler: arrays_as_list,
    },
    // cite: libcore Arrays.java#fill
    MethodSpec {
        name: "fill",
        proto: "([II)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([FF)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([BB)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([ZZ)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([SS)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([JJ)V",
        handler: arrays_fill_long_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([Ljava/lang/Object;Ljava/lang/Object;)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([JIIJ)V",
        handler: arrays_fill_long_range,
    },
    MethodSpec {
        name: "fill",
        proto: "([IIII)V",
        handler: arrays_fill_int_range,
    },
    MethodSpec {
        name: "fill",
        proto: "([Ljava/lang/Object;IILjava/lang/Object;)V",
        handler: arrays_fill_object_range,
    },
    MethodSpec {
        name: "equals",
        proto: "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
        handler: arrays_equals_object,
    },
    MethodSpec {
        name: "sort",
        proto: "([III)V",
        handler: arrays_sort_int_range,
    },
    MethodSpec {
        name: "copyOf",
        proto: "([Ljava/lang/Object;I)[Ljava/lang/Object;",
        handler: arrays_copy_of_object,
    },
    MethodSpec {
        name: "copyOfRange",
        proto: "([Ljava/lang/Object;II)[Ljava/lang/Object;",
        handler: arrays_copy_of_range_object,
    },
    MethodSpec {
        name: "copyOfRange",
        proto: "([Ljava/lang/Object;IILjava/lang/Class;)[Ljava/lang/Object;",
        handler: arrays_copy_of_range_object,
    },
    MethodSpec {
        name: "copyOf",
        proto: "([II)[I",
        handler: arrays_copy_of_int,
    },
    MethodSpec {
        name: "copyOf",
        proto: "([JI)[J",
        handler: arrays_copy_of_long,
    },
];

const COLLECTIONS_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "singletonList",
        proto: "(Ljava/lang/Object;)Ljava/util/List;",
        handler: collections_singleton_list,
    },
    MethodSpec {
        name: "singletonMap",
        proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;",
        handler: collections_singleton_map,
    },
    MethodSpec {
        name: "emptyList",
        proto: "()Ljava/util/List;",
        handler: collections_empty_list,
    },
    MethodSpec {
        name: "reverse",
        proto: "(Ljava/util/List;)V",
        handler: collections_reverse,
    },
    MethodSpec {
        name: "sort",
        proto: "(Ljava/util/List;)V",
        handler: collections_sort,
    },
    MethodSpec {
        name: "unmodifiableList",
        proto: "(Ljava/util/List;)Ljava/util/List;",
        handler: collections_identity,
    },
    MethodSpec {
        name: "binarySearch",
        proto: "(Ljava/util/List;Ljava/lang/Object;)I",
        handler: collections_binary_search,
    },
    MethodSpec {
        name: "singleton",
        proto: "(Ljava/lang/Object;)Ljava/util/Set;",
        handler: collections_singleton,
    },
    MethodSpec {
        name: "newSetFromMap",
        proto: "(Ljava/util/Map;)Ljava/util/Set;",
        handler: collections_new_set_from_map,
    },
    MethodSpec {
        name: "emptyMap",
        proto: "()Ljava/util/Map;",
        handler: collections_empty_map,
    },
    MethodSpec {
        name: "unmodifiableMap",
        proto: "(Ljava/util/Map;)Ljava/util/Map;",
        handler: collections_identity,
    },
    MethodSpec {
        name: "synchronizedMap",
        proto: "(Ljava/util/Map;)Ljava/util/Map;",
        handler: collections_synchronized_map,
    },
];

const UUID_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "randomUUID",
        proto: "()Ljava/util/UUID;",
        handler: uuid_random,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: uuid_to_string,
    },
];

// cite: libcore Arrays.java#Arrays
// cite: libcore Collections.java#Collections
// cite: libcore UUID.java#UUID
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Arrays;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ARRAYS_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Collections;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: COLLECTIONS_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/UUID;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: UUID_METHODS,
    },
];

fn arrays_as_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_as_list(invocation)
        .map(DexExecutionResult::Value))
}

// cite: libcore Arrays.java#fill
fn arrays_fill_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([array, value]) = call.args() else {
        return Ok(None);
    };
    let Some(len) = call.vm().array_len(array) else {
        return Ok(None);
    };
    for i in 0..len {
        call.vm().array_set(array, i, value.clone());
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Arrays.java#fill
fn arrays_fill_long_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (array, val) = match args {
        [array, DexValue::Long(v)] => (array, *v),
        [array, DexValue::Long(lo), DexValue::Long(hi)] if lo == hi => (array, *lo),
        _ => return Ok(None),
    };
    let Some(len) = call.vm().array_len(array) else {
        return Ok(None);
    };
    for i in 0..len {
        call.vm().array_set(array, i, DexValue::Long(val));
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_fill_long_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_fill_long_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_fill_int_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_fill_int_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_fill_object_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_fill_object_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_equals_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_equals_object(invocation)
        .map(DexExecutionResult::Int))
}

fn arrays_sort_int_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_sort_int_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_copy_of_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_object(invocation)
        .map(DexExecutionResult::Value))
}

fn arrays_copy_of_range_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_range_object(invocation)
        .map(DexExecutionResult::Value))
}

fn arrays_copy_of_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_int(invocation)
        .map(DexExecutionResult::Value))
}

fn arrays_copy_of_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_long(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_singleton_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_singleton_list(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_singleton_map(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Collections.java#singletonMap
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_singleton_map(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_empty_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().collections_empty_list(),
    )))
}

fn collections_reverse(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().collections_reverse_list(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn collections_sort(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .collections_sort_list(invocation, call.depth())?
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn collections_identity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(
        crate::framework::java::util::impls::collections_identity(invocation)
            .map(DexExecutionResult::Value),
    )
}

fn collections_binary_search(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_binary_search(invocation, call.depth())?
        .map(DexExecutionResult::Int))
}

fn collections_singleton(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_singleton_set(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_new_set_from_map(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_new_set_from_map(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_empty_map(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Ljava/util/Map;:collections:emptyMap"),
    ))))
}

fn collections_synchronized_map(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(
        <dyn crate::framework::vm::FrameworkVm>::collections_synchronized_map(invocation)
            .map(DexExecutionResult::Value),
    )
}

fn uuid_random(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore UUID.java#randomUUID
    let Some(value) = random_uuid_string() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/util/UUID;:{value}")),
    ))))
}

fn uuid_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore UUID.java#toString
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let DexValue::Reference(reference) = &invocation.arguments[0] else {
        return Ok(None);
    };
    let Some(value) = reference
        .strip_prefix("Ljava/util/UUID;:")
        .map(str::to_owned)
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(value),
    ))))
}

// cite: libcore UUID.java#randomUUID
fn random_uuid_string() -> Option<String> {
    use std::io::Read;

    let mut bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .ok()?
        .read_exact(&mut bytes)
        .ok()?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    Some(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15]
    ))
}
