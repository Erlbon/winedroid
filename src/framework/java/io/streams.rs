use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::java::text::impls as java_text;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkRegistry, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE,
    ACC_PUBLIC,
};

// cite: libcore Closeable.java#Closeable
// cite: libcore Flushable.java#Flushable
// cite: libcore Serializable.java#Serializable
// cite: libcore InputStream.java#InputStream
// cite: libcore OutputStream.java#OutputStream
// cite: libcore FilterOutputStream.java#FilterOutputStream
// cite: libcore ByteArrayOutputStream.java#ByteArrayOutputStream
// cite: libcore PrintStream.java#PrintStream
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/io/Closeable;",
        superclass: None,
        interfaces: &["Ljava/lang/AutoCloseable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Closeable.java#close
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: closeable_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/Flushable;",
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
        descriptor: "Ljava/io/Serializable;",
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
        descriptor: "Ljava/io/IOException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileNotFoundException;",
        superclass: Some("Ljava/io/IOException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/InputStream;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore InputStream.java#read, close
            MethodSpec {
                name: "read",
                proto: "()I",
                handler: input_stream_read_byte,
            },
            MethodSpec {
                name: "read",
                proto: "([B)I",
                handler: input_stream_read_bytes,
            },
            MethodSpec {
                name: "read",
                proto: "([BII)I",
                handler: input_stream_read_bytes_range,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: input_stream_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileInputStream;",
        superclass: Some("Ljava/io/InputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "(Ljava/io/File;)V",
            handler: file_input_stream_init,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/OutputStream;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Closeable;", "Ljava/io/Flushable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore OutputStream.java#write, flush, close
            MethodSpec {
                name: "write",
                proto: "(I)V",
                handler: output_stream_write_byte,
            },
            MethodSpec {
                name: "write",
                proto: "([B)V",
                handler: output_stream_write_bytes,
            },
            MethodSpec {
                name: "write",
                proto: "([BII)V",
                handler: output_stream_write_bytes_range,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: output_stream_flush,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: output_stream_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FilterOutputStream;",
        superclass: Some("Ljava/io/OutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileOutputStream;",
        superclass: Some("Ljava/io/OutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FileOutputStream.java#FileOutputStream, getChannel, write, flush, close
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/File;)V",
                handler: file_output_stream_init,
            },
            MethodSpec {
                name: "getChannel",
                proto: "()Ljava/nio/channels/FileChannel;",
                handler: file_output_stream_get_channel,
            },
            MethodSpec {
                name: "write",
                proto: "(I)V",
                handler: output_stream_write_byte,
            },
            MethodSpec {
                name: "write",
                proto: "([B)V",
                handler: output_stream_write_bytes,
            },
            MethodSpec {
                name: "write",
                proto: "([BII)V",
                handler: output_stream_write_bytes_range,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: output_stream_flush,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: output_stream_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/ByteArrayOutputStream;",
        superclass: Some("Ljava/io/OutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ByteArrayOutputStream.java#ByteArrayOutputStream, toByteArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "toByteArray",
                proto: "()[B",
                handler: byte_array_output_stream_to_byte_array,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/DataOutputStream;",
        superclass: Some("Ljava/io/FilterOutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/OutputStream;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeShort",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeInt",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeByte",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeBoolean",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeUTF",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: return_zero,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/PrintStream;",
        superclass: Some("Ljava/io/FilterOutputStream;"),
        interfaces: &["Ljava/lang/Appendable;", "Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "print",
                proto: "(Ljava/lang/Object;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "print",
                proto: "(Ljava/lang/String;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "print",
                proto: "(I)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "print",
                proto: "(Z)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(Ljava/lang/Object;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(Ljava/lang/String;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(I)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(Z)V",
                handler: print_stream_write,
            },
        ],
    },
];

fn print_stream_write(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if java_text::print_stream_write(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Closeable.java#close
fn closeable_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let Some(receiver_desc) = call.value_class_descriptor(&receiver).map(str::to_owned) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if receiver_desc == "Ljava/io/Closeable;" {
        return Ok(Some(DexExecutionResult::Void));
    }
    let close_method = DexMethodId {
        class_descriptor: receiver_desc.clone(),
        name: "close".to_owned(),
        proto: DexProto {
            shorty: "V".to_owned(),
            return_type: "V".to_owned(),
            parameters: Vec::new(),
        },
    };
    if let Some(resolved) = call
        .vm()
        .resolve_exact_method_in_class_hierarchy(&receiver_desc, &close_method)?
    {
        let result =
            call.vm()
                .execute_method(None, &resolved, Some(&[receiver]), call.depth() + 1)?;
        return Ok(Some(result));
    }
    let registry = FrameworkRegistry::global();
    let mut cursor = Some(receiver_desc.as_str());
    while let Some(desc) = cursor {
        if desc != "Ljava/io/Closeable;" {
            if let Some(handler) = registry.method(desc, "close", "()V") {
                return handler(call);
            }
        }
        cursor = registry.class(desc).and_then(|spec| spec.superclass);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn input_stream_read_byte(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let Some(key) = call.vm().resolve_input_stream_key(receiver) else {
        return Ok(Some(DexExecutionResult::Int(-1)));
    };
    let mut io_net = call.io_net_mut();
    let Some(stream) = io_net.input_stream_values.get_mut(&key) else {
        return Ok(Some(DexExecutionResult::Int(-1)));
    };
    if stream.position >= stream.bytes.len() {
        return Ok(Some(DexExecutionResult::Int(-1)));
    }
    let byte = i32::from(stream.bytes[stream.position]);
    stream.position += 1;
    Ok(Some(DexExecutionResult::Int(byte)))
}

fn input_stream_read_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let Some(len) = call.vm().array_len(&args[1]) else {
        return Ok(None);
    };
    input_stream_read_into(call, &args[0], &args[1], 0, len)
}

fn input_stream_read_bytes_range(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    let crate::dex_interpreter::DexValue::Int(offset) = args[2] else {
        return Ok(None);
    };
    let crate::dex_interpreter::DexValue::Int(length) = args[3] else {
        return Ok(None);
    };
    let (Ok(offset), Ok(length)) = (usize::try_from(offset), usize::try_from(length)) else {
        return Ok(None);
    };
    input_stream_read_into(call, &args[0], &args[1], offset, length)
}

fn input_stream_read_into(
    call: &mut FrameworkCall<'_>,
    receiver: &crate::dex_interpreter::DexValue,
    buffer: &crate::dex_interpreter::DexValue,
    offset: usize,
    length: usize,
) -> Result<Option<DexExecutionResult>> {
    if length == 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let Some(key) = call.vm().resolve_input_stream_key(receiver) else {
        return Ok(Some(DexExecutionResult::Int(-1)));
    };
    let chunk: Vec<u8> = {
        let mut io_net = call.io_net_mut();
        let Some(stream) = io_net.input_stream_values.get_mut(&key) else {
            return Ok(Some(DexExecutionResult::Int(-1)));
        };
        if stream.position >= stream.bytes.len() {
            return Ok(Some(DexExecutionResult::Int(-1)));
        }
        let available = (stream.bytes.len() - stream.position).min(length);
        let slice = stream.bytes[stream.position..stream.position + available].to_vec();
        stream.position += available;
        slice
    };
    for (idx, byte) in chunk.iter().enumerate() {
        call.vm().array_set(
            buffer,
            offset + idx,
            crate::dex_interpreter::DexValue::Int(i32::from(*byte as i8)),
        );
    }
    Ok(Some(DexExecutionResult::Int(chunk.len() as i32)))
}

fn input_stream_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    if let Some(key) = call.vm().resolve_input_stream_key(receiver) {
        call.io_net_mut().input_stream_values.remove(&key);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn output_stream_write_byte(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let crate::dex_interpreter::DexValue::Int(byte) = args[1] else {
        return Ok(None);
    };
    Ok(call.vm().output_stream_write_slice(&args[0], &[byte as u8]))
}

fn output_stream_write_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let Some(bytes) = read_guest_byte_array(call.vm(), &args[1], 0, None) else {
        return Ok(None);
    };
    Ok(call.vm().output_stream_write_slice(&args[0], &bytes))
}

fn output_stream_write_bytes_range(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    let crate::dex_interpreter::DexValue::Int(offset) = args[2] else {
        return Ok(None);
    };
    let crate::dex_interpreter::DexValue::Int(length) = args[3] else {
        return Ok(None);
    };
    let (Ok(offset), Ok(length)) = (usize::try_from(offset), usize::try_from(length)) else {
        return Ok(None);
    };
    let Some(bytes) = read_guest_byte_array(call.vm(), &args[1], offset, Some(length)) else {
        return Ok(None);
    };
    Ok(call.vm().output_stream_write_slice(&args[0], &bytes))
}

fn read_guest_byte_array(
    vm: &dyn crate::framework::vm::FrameworkVm,
    array: &crate::dex_interpreter::DexValue,
    offset: usize,
    length: Option<usize>,
) -> Option<Vec<u8>> {
    let total = vm.array_len(array)?;
    let count = length.unwrap_or_else(|| total.saturating_sub(offset));
    if offset.checked_add(count)? > total {
        return None;
    }
    let mut bytes = Vec::with_capacity(count);
    for idx in offset..offset + count {
        match vm.array_get(array, idx) {
            Some(crate::dex_interpreter::DexValue::Int(v)) => bytes.push(v as u8),
            _ => return None,
        }
    }
    Some(bytes)
}

fn output_stream_flush(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(call.vm().output_stream_flush(receiver))
}

fn output_stream_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(stream) = call.io_net_mut().socket_output_streams.remove(&key) {
        if let Ok(guard) = stream.lock() {
            let _ = guard.shutdown(std::net::Shutdown::Write);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn file_input_stream_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().initialize_file_input_stream_from_file(invocation))
}

fn file_output_stream_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_file_output_stream_from_file(invocation))
}

fn file_output_stream_get_channel(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .file_output_stream_channel(invocation)
        .map(DexExecutionResult::Value))
}

fn byte_array_output_stream_to_byte_array(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.alloc_filled_array("[B", Vec::new()),
    )))
}
