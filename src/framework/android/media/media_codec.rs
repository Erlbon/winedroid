use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::{MediaCodecEntry, MediaCodecQueuedOutput, NioBuffer, NioBufferKind};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_FINAL,
    ACC_PUBLIC,
};

const CODEC_BUFFER_SLOTS: usize = 4;
const CODEC_BUFFER_CAPACITY: usize = 16_384;
const INFO_TRY_AGAIN_LATER: i32 = -1;
const INFO_OUTPUT_FORMAT_CHANGED: i32 = -2;
const INFO_OUTPUT_BUFFERS_CHANGED: i32 = -3;

// cite: frameworks-base MediaFormat.java#MediaFormat, createAudioFormat, setInteger, getInteger, setLong, getLong, setFloat, getFloat, setString, getString, setByteBuffer, getByteBuffer, containsKey
// cite: frameworks-base MediaCodec.java#createEncoderByType, createDecoderByType, configure, start, stop, release, flush, dequeueInputBuffer, getInputBuffer, getInputBuffers, queueInputBuffer, dequeueOutputBuffer, getOutputBuffer, getOutputBuffers, getOutputFormat, releaseOutputBuffer
// cite: frameworks-base NoiseSuppressor.java#isAvailable
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaFormat;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: format_init,
            },
            MethodSpec {
                name: "createAudioFormat",
                proto: "(Ljava/lang/String;II)Landroid/media/MediaFormat;",
                handler: format_create_audio,
            },
            MethodSpec {
                name: "setInteger",
                proto: "(Ljava/lang/String;I)V",
                handler: format_set_value,
            },
            MethodSpec {
                name: "getInteger",
                proto: "(Ljava/lang/String;)I",
                handler: format_get_integer,
            },
            MethodSpec {
                name: "getInteger",
                proto: "(Ljava/lang/String;I)I",
                handler: format_get_integer_default,
            },
            MethodSpec {
                name: "setLong",
                proto: "(Ljava/lang/String;J)V",
                handler: format_set_value,
            },
            MethodSpec {
                name: "getLong",
                proto: "(Ljava/lang/String;)J",
                handler: format_get_long,
            },
            MethodSpec {
                name: "setFloat",
                proto: "(Ljava/lang/String;F)V",
                handler: format_set_float,
            },
            MethodSpec {
                name: "getFloat",
                proto: "(Ljava/lang/String;)F",
                handler: format_get_float,
            },
            MethodSpec {
                name: "setString",
                proto: "(Ljava/lang/String;Ljava/lang/String;)V",
                handler: format_set_value,
            },
            MethodSpec {
                name: "getString",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: format_get_object,
            },
            MethodSpec {
                name: "setByteBuffer",
                proto: "(Ljava/lang/String;Ljava/nio/ByteBuffer;)V",
                handler: format_set_value,
            },
            MethodSpec {
                name: "getByteBuffer",
                proto: "(Ljava/lang/String;)Ljava/nio/ByteBuffer;",
                handler: format_get_object,
            },
            MethodSpec {
                name: "containsKey",
                proto: "(Ljava/lang/String;)Z",
                handler: format_contains_key,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaCodec;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "INFO_TRY_AGAIN_LATER",
                type_descriptor: "I",
                value: StaticFieldValue::Int(INFO_TRY_AGAIN_LATER),
            },
            StaticFieldSpec {
                name: "INFO_OUTPUT_FORMAT_CHANGED",
                type_descriptor: "I",
                value: StaticFieldValue::Int(INFO_OUTPUT_FORMAT_CHANGED),
            },
            StaticFieldSpec {
                name: "INFO_OUTPUT_BUFFERS_CHANGED",
                type_descriptor: "I",
                value: StaticFieldValue::Int(INFO_OUTPUT_BUFFERS_CHANGED),
            },
            StaticFieldSpec {
                name: "BUFFER_FLAG_KEY_FRAME",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
            StaticFieldSpec {
                name: "BUFFER_FLAG_CODEC_CONFIG",
                type_descriptor: "I",
                value: StaticFieldValue::Int(2),
            },
            StaticFieldSpec {
                name: "BUFFER_FLAG_END_OF_STREAM",
                type_descriptor: "I",
                value: StaticFieldValue::Int(4),
            },
            StaticFieldSpec {
                name: "CONFIGURE_FLAG_ENCODE",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "createEncoderByType",
                proto: "(Ljava/lang/String;)Landroid/media/MediaCodec;",
                handler: codec_create_by_type,
            },
            MethodSpec {
                name: "createDecoderByType",
                proto: "(Ljava/lang/String;)Landroid/media/MediaCodec;",
                handler: codec_create_by_type,
            },
            MethodSpec {
                name: "configure",
                proto: "(Landroid/media/MediaFormat;Landroid/view/Surface;Landroid/media/MediaCrypto;I)V",
                handler: codec_configure,
            },
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: codec_start,
            },
            MethodSpec {
                name: "stop",
                proto: "()V",
                handler: codec_stop,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: codec_release,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: codec_flush,
            },
            MethodSpec {
                name: "dequeueInputBuffer",
                proto: "(J)I",
                handler: codec_dequeue_input_buffer,
            },
            MethodSpec {
                name: "getInputBuffer",
                proto: "(I)Ljava/nio/ByteBuffer;",
                handler: codec_get_input_buffer,
            },
            MethodSpec {
                name: "getInputBuffers",
                proto: "()[Ljava/nio/ByteBuffer;",
                handler: codec_get_input_buffers,
            },
            MethodSpec {
                name: "queueInputBuffer",
                proto: "(IIIJI)V",
                handler: codec_queue_input_buffer,
            },
            MethodSpec {
                name: "dequeueOutputBuffer",
                proto: "(Landroid/media/MediaCodec$BufferInfo;J)I",
                handler: codec_dequeue_output_buffer,
            },
            MethodSpec {
                name: "getOutputBuffer",
                proto: "(I)Ljava/nio/ByteBuffer;",
                handler: codec_get_output_buffer,
            },
            MethodSpec {
                name: "getOutputBuffers",
                proto: "()[Ljava/nio/ByteBuffer;",
                handler: codec_get_output_buffers,
            },
            MethodSpec {
                name: "getOutputFormat",
                proto: "()Landroid/media/MediaFormat;",
                handler: codec_get_output_format,
            },
            MethodSpec {
                name: "releaseOutputBuffer",
                proto: "(IZ)V",
                handler: codec_release_output_buffer,
            },
        ],
    },
    // cite: frameworks-base AudioEffect.java#AudioEffect
    // cite: frameworks-base NoiseSuppressor.java#NoiseSuppressor, isAvailable
    FrameworkClassSpec {
        descriptor: "Landroid/media/audiofx/AudioEffect;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/audiofx/NoiseSuppressor;",
        superclass: Some("Landroid/media/audiofx/AudioEffect;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "isAvailable",
            proto: "()Z",
            handler: return_false,
        }],
    },
];

fn return_false(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn format_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_formats
        .entry(key)
        .or_default();
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaFormat.java#createAudioFormat
fn format_create_audio(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([mime_arg, DexValue::Int(sample_rate), DexValue::Int(channel_count)]) = call.args()
    else {
        return Ok(None);
    };
    let mime = call.vm().string_text(mime_arg).unwrap_or_default();
    let sample_rate = *sample_rate;
    let channel_count = *channel_count;
    let obj = call
        .vm()
        .allocate_object("Landroid/media/MediaFormat;".to_owned());
    let key = call.value_identity_key(&obj);
    let mut map = HashMap::new();
    map.insert("mime".to_owned(), DexValue::String(Rc::from(mime)));
    map.insert("sample-rate".to_owned(), DexValue::Int(sample_rate));
    map.insert("channel-count".to_owned(), DexValue::Int(channel_count));
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_formats
        .insert(key, map);
    Ok(Some(DexExecutionResult::Value(obj)))
}

fn format_set_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(name_arg), Some(val)) = (args.first(), args.get(1), args.get(2))
    else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let val = val.clone();
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_formats
        .entry(key)
        .or_default()
        .insert(name, val);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaFormat.java#setFloat
fn format_set_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg, val]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(None);
    };
    let float_val = match val {
        DexValue::Float(f) => *f,
        DexValue::Int(bits) => f32::from_bits(*bits as u32),
        _ => return Ok(None),
    };
    let key = call.value_identity_key(receiver);
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_formats
        .entry(key)
        .or_default()
        .insert(name, DexValue::Float(float_val));
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaFormat.java#getInteger
fn format_get_integer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    };
    let key = call.value_identity_key(receiver);
    let stored = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_formats
        .get(&key)
        .and_then(|map| map.get(&name))
        .cloned();
    match stored {
        Some(DexValue::Int(i)) => Ok(Some(DexExecutionResult::Int(i))),
        None | Some(DexValue::Null) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        ))),
        Some(_) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ClassCastException;"),
        ))),
    }
}

fn format_get_integer_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg, DexValue::Int(default_val)]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(Some(DexExecutionResult::Int(*default_val)));
    };
    let key = call.value_identity_key(receiver);
    let value = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_formats
        .get(&key)
        .and_then(|map| map.get(&name))
        .and_then(|v| match v {
            DexValue::Int(i) => Some(*i),
            _ => None,
        })
        .unwrap_or(*default_val);
    Ok(Some(DexExecutionResult::Int(value)))
}

// cite: frameworks-base MediaFormat.java#getLong
fn format_get_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    };
    let key = call.value_identity_key(receiver);
    let stored = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_formats
        .get(&key)
        .and_then(|map| map.get(&name))
        .cloned();
    match stored {
        Some(DexValue::Long(l)) => Ok(Some(DexExecutionResult::Value(DexValue::Long(l)))),
        None | Some(DexValue::Null) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        ))),
        Some(_) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ClassCastException;"),
        ))),
    }
}

// cite: frameworks-base MediaFormat.java#getFloat
fn format_get_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    };
    let key = call.value_identity_key(receiver);
    let stored = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_formats
        .get(&key)
        .and_then(|map| map.get(&name))
        .cloned();
    match stored {
        Some(DexValue::Float(f)) => Ok(Some(DexExecutionResult::Value(DexValue::Float(f)))),
        None | Some(DexValue::Null) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        ))),
        Some(_) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ClassCastException;"),
        ))),
    }
}

fn format_get_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let value = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_formats
        .get(&key)
        .and_then(|map| map.get(&name))
        .cloned()
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn format_contains_key(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, name_arg]) = call.args() else {
        return Ok(None);
    };
    let Some(name) = call.vm().string_text(name_arg) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let found = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_formats
        .get(&key)
        .is_some_and(|map| map.contains_key(&name));
    Ok(Some(DexExecutionResult::Int(i32::from(found))))
}

fn allocate_codec_byte_buffer(call: &mut FrameworkCall<'_>) -> DexValue {
    let obj = call
        .vm()
        .allocate_object("Ljava/nio/ByteBuffer;".to_owned());
    let key = call.value_identity_key(&obj);
    call.vm().framework().nio.borrow_mut().buffers.insert(
        key,
        NioBuffer::allocate(NioBufferKind::Byte, CODEC_BUFFER_CAPACITY, true),
    );
    obj
}

// cite: frameworks-base MediaCodec.java#createEncoderByType, createDecoderByType
fn codec_create_by_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let obj = call
        .vm()
        .allocate_object("Landroid/media/MediaCodec;".to_owned());
    let mut input_buffers = Vec::with_capacity(CODEC_BUFFER_SLOTS);
    let mut output_buffers = Vec::with_capacity(CODEC_BUFFER_SLOTS);
    for _ in 0..CODEC_BUFFER_SLOTS {
        input_buffers.push(allocate_codec_byte_buffer(call));
        output_buffers.push(allocate_codec_byte_buffer(call));
    }
    let key = call.value_identity_key(&obj);
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_codecs
        .insert(
            key,
            MediaCodecEntry {
                format: None,
                started: false,
                output_format_emitted: false,
                input_buffers,
                output_buffers,
                free_input_slots: (0..CODEC_BUFFER_SLOTS).collect(),
                free_output_slots: (0..CODEC_BUFFER_SLOTS).collect(),
                queued_outputs: VecDeque::new(),
            },
        );
    Ok(Some(DexExecutionResult::Value(obj)))
}

// cite: frameworks-base MediaCodec.java#configure
fn codec_configure(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(format)) = (args.first(), args.get(1)) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let format = format.clone();
    if let Some(entry) = call
        .vm()
        .framework()
        .audio
        .borrow_mut()
        .media_codecs
        .get_mut(&key)
    {
        entry.format = Some(format);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaCodec.java#start
fn codec_start(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call
        .vm()
        .framework()
        .audio
        .borrow_mut()
        .media_codecs
        .get_mut(&key)
    {
        entry.started = true;
        entry.output_format_emitted = false;
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaCodec.java#stop
fn codec_stop(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call
        .vm()
        .framework()
        .audio
        .borrow_mut()
        .media_codecs
        .get_mut(&key)
    {
        entry.started = false;
        entry.queued_outputs.clear();
        entry.free_input_slots = (0..entry.input_buffers.len()).collect();
        entry.free_output_slots = (0..entry.output_buffers.len()).collect();
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaCodec.java#release
fn codec_release(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let removed = call
        .vm()
        .framework()
        .audio
        .borrow_mut()
        .media_codecs
        .remove(&key);
    if let Some(entry) = removed {
        let mut nio = call.vm().framework().nio.borrow_mut();
        for buf in entry
            .input_buffers
            .iter()
            .chain(entry.output_buffers.iter())
        {
            nio.buffers.remove(&call.value_identity_key(buf));
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaCodec.java#flush
fn codec_flush(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call
        .vm()
        .framework()
        .audio
        .borrow_mut()
        .media_codecs
        .get_mut(&key)
    {
        entry.queued_outputs.clear();
        entry.free_input_slots = (0..entry.input_buffers.len()).collect();
        entry.free_output_slots = (0..entry.output_buffers.len()).collect();
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaCodec.java#dequeueInputBuffer
fn codec_dequeue_input_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let slot = {
        let mut audio = call.vm().framework().audio.borrow_mut();
        let Some(entry) = audio.media_codecs.get_mut(&key) else {
            drop(audio);
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalStateException;"),
            )));
        };
        if !entry.started {
            drop(audio);
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalStateException;"),
            )));
        }
        entry.free_input_slots.pop_front()
    };
    Ok(Some(DexExecutionResult::Int(
        slot.map_or(INFO_TRY_AGAIN_LATER, |idx| idx as i32),
    )))
}

// cite: frameworks-base MediaCodec.java#getInputBuffer
fn codec_get_input_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let buf = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_codecs
        .get(&key)
        .and_then(|entry| {
            usize::try_from(*index)
                .ok()
                .and_then(|i| entry.input_buffers.get(i))
        })
        .cloned();
    if let Some(buf) = buf {
        let buf_key = call.value_identity_key(&buf);
        if let Some(nio_buf) = call
            .vm()
            .framework()
            .nio
            .borrow_mut()
            .buffers
            .get_mut(&buf_key)
        {
            nio_buf.position = 0;
            nio_buf.limit = nio_buf.capacity;
        }
        return Ok(Some(DexExecutionResult::Value(buf)));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base MediaCodec.java#getInputBuffers
fn codec_get_input_buffers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let buffers = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_codecs
        .get(&key)
        .map(|entry| entry.input_buffers.clone())
        .unwrap_or_default();
    let arr = call
        .vm()
        .allocate_filled_array("[Ljava/nio/ByteBuffer;".to_owned(), buffers);
    Ok(Some(DexExecutionResult::Value(arr)))
}

// cite: frameworks-base MediaCodec.java#queueInputBuffer
fn codec_queue_input_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, index, offset, size, pts, flags) = match args {
        [r, DexValue::Int(i), DexValue::Int(o), DexValue::Int(s), DexValue::Long(p), DexValue::Int(f)] => {
            (r, *i, *o, *s, *p, *f)
        }
        [r, DexValue::Int(i), DexValue::Int(o), DexValue::Int(s), DexValue::Long(p), DexValue::Long(_), DexValue::Int(f)] => {
            (r, *i, *o, *s, *p, *f)
        }
        _ => return Ok(None),
    };
    let key = call.value_identity_key(receiver);
    let mut audio = call.vm().framework().audio.borrow_mut();
    let Some(entry) = audio.media_codecs.get_mut(&key) else {
        drop(audio);
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalStateException;"),
        )));
    };
    if !entry.started {
        drop(audio);
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalStateException;"),
        )));
    }
    let Ok(input_slot) = usize::try_from(index) else {
        drop(audio);
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalArgumentException;"),
        )));
    };
    let Some(in_val) = entry.input_buffers.get(input_slot).cloned() else {
        drop(audio);
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalArgumentException;"),
        )));
    };
    if !entry.free_input_slots.contains(&input_slot) {
        entry.free_input_slots.push_back(input_slot);
    }
    let copy_size = size.max(0) as usize;
    let copy_offset = offset.max(0) as usize;
    let in_key = call.value_identity_key(&in_val);
    let bytes = call
        .vm()
        .framework()
        .nio
        .borrow()
        .buffers
        .get(&in_key)
        .map(|src| {
            let data = src.storage.borrow();
            let start = src.byte_offset.saturating_add(copy_offset).min(data.len());
            let end = start.saturating_add(copy_size).min(data.len());
            data[start..end].to_vec()
        })
        .unwrap_or_default();
    entry.queued_outputs.push_back(MediaCodecQueuedOutput {
        bytes,
        presentation_time_us: pts,
        flags,
    });
    Ok(Some(DexExecutionResult::Void))
}

fn buffer_info_field(name: &str, type_descriptor: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/media/MediaCodec$BufferInfo;".to_owned(),
        name: name.to_owned(),
        type_descriptor: type_descriptor.to_owned(),
    }
}

// cite: frameworks-base MediaCodec.java#dequeueOutputBuffer
fn codec_dequeue_output_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(info)) = (args.first(), args.get(1)) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let info = info.clone();
    let dequeued = {
        let mut audio = call.vm().framework().audio.borrow_mut();
        let Some(entry) = audio.media_codecs.get_mut(&key) else {
            drop(audio);
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalStateException;"),
            )));
        };
        if !entry.started {
            drop(audio);
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalStateException;"),
            )));
        }
        if !entry.output_format_emitted {
            entry.output_format_emitted = true;
            return Ok(Some(DexExecutionResult::Int(INFO_OUTPUT_FORMAT_CHANGED)));
        }
        if entry.queued_outputs.is_empty() {
            return Ok(Some(DexExecutionResult::Int(INFO_TRY_AGAIN_LATER)));
        }
        let Some(out_slot) = entry.free_output_slots.pop_front() else {
            return Ok(Some(DexExecutionResult::Int(INFO_TRY_AGAIN_LATER)));
        };
        let frame = entry.queued_outputs.pop_front().unwrap();
        let out_buf = entry.output_buffers.get(out_slot).cloned();
        (out_slot, out_buf, frame)
    };
    let (out_slot, out_buf, frame) = dequeued;
    let written = if let Some(out_val) = out_buf {
        let out_key = call.value_identity_key(&out_val);
        let mut nio = call.vm().framework().nio.borrow_mut();
        if let Some(dst) = nio.buffers.get_mut(&out_key) {
            let mut data = dst.storage.borrow_mut();
            let n = frame
                .bytes
                .len()
                .min(data.len().saturating_sub(dst.byte_offset));
            data[dst.byte_offset..dst.byte_offset + n].copy_from_slice(&frame.bytes[..n]);
            dst.position = 0;
            dst.limit = n;
            n as i32
        } else {
            0
        }
    } else {
        0
    };
    call.write_field(&info, &buffer_info_field("offset", "I"), DexValue::Int(0));
    call.write_field(
        &info,
        &buffer_info_field("size", "I"),
        DexValue::Int(written),
    );
    call.write_field(
        &info,
        &buffer_info_field("presentationTimeUs", "J"),
        DexValue::Long(frame.presentation_time_us),
    );
    call.write_field(
        &info,
        &buffer_info_field("flags", "I"),
        DexValue::Int(frame.flags),
    );
    Ok(Some(DexExecutionResult::Int(out_slot as i32)))
}

// cite: frameworks-base MediaCodec.java#getOutputBuffer
fn codec_get_output_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let buf = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_codecs
        .get(&key)
        .and_then(|entry| {
            usize::try_from(*index)
                .ok()
                .and_then(|i| entry.output_buffers.get(i))
        })
        .cloned()
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(buf)))
}

// cite: frameworks-base MediaCodec.java#getOutputBuffers
fn codec_get_output_buffers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let buffers = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_codecs
        .get(&key)
        .map(|entry| entry.output_buffers.clone())
        .unwrap_or_default();
    let arr = call
        .vm()
        .allocate_filled_array("[Ljava/nio/ByteBuffer;".to_owned(), buffers);
    Ok(Some(DexExecutionResult::Value(arr)))
}

// cite: frameworks-base MediaCodec.java#getOutputFormat
fn codec_get_output_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let format = call
        .vm()
        .framework()
        .audio
        .borrow()
        .media_codecs
        .get(&key)
        .and_then(|entry| entry.format.clone())
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(format)))
}

// cite: frameworks-base MediaCodec.java#releaseOutputBuffer
fn codec_release_output_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index), _]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Ok(slot) = usize::try_from(*index) {
        if let Some(entry) = call
            .vm()
            .framework()
            .audio
            .borrow_mut()
            .media_codecs
            .get_mut(&key)
        {
            if slot < entry.output_buffers.len() && !entry.free_output_slots.contains(&slot) {
                entry.free_output_slots.push_back(slot);
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}
