use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, InstanceFieldSpec, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_FINAL, ACC_PUBLIC,
};

const STATE_UNINITIALIZED: i32 = 0;
const STATE_INITIALIZED: i32 = 1;
const RECORDSTATE_STOPPED: i32 = 1;
const RECORDSTATE_RECORDING: i32 = 3;
const ERROR_BAD_VALUE: i32 = -2;
const ERROR_INVALID_OPERATION: i32 = -3;
const READ_BLOCKING: i32 = 0;
const READ_NON_BLOCKING: i32 = 1;
const CHANNEL_IN_MONO: i32 = 16;
const CHANNEL_IN_STEREO: i32 = 12;
const ENCODING_PCM_16BIT: i32 = 2;
const ENCODING_PCM_8BIT: i32 = 3;
const ENCODING_PCM_FLOAT: i32 = 4;

// cite: frameworks-base AudioRecord.java#AudioRecord, getMinBufferSize, startRecording, stop, release, read, getState, getRecordingState, getSampleRate, getChannelCount, getAudioFormat, getChannelConfiguration, getAudioSessionId
// cite: frameworks-base MediaCodec.java#BufferInfo, set
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioRecord;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "STATE_UNINITIALIZED",
                type_descriptor: "I",
                value: StaticFieldValue::Int(STATE_UNINITIALIZED),
            },
            StaticFieldSpec {
                name: "STATE_INITIALIZED",
                type_descriptor: "I",
                value: StaticFieldValue::Int(STATE_INITIALIZED),
            },
            StaticFieldSpec {
                name: "RECORDSTATE_STOPPED",
                type_descriptor: "I",
                value: StaticFieldValue::Int(RECORDSTATE_STOPPED),
            },
            StaticFieldSpec {
                name: "RECORDSTATE_RECORDING",
                type_descriptor: "I",
                value: StaticFieldValue::Int(RECORDSTATE_RECORDING),
            },
            StaticFieldSpec {
                name: "SUCCESS",
                type_descriptor: "I",
                value: StaticFieldValue::Int(0),
            },
            StaticFieldSpec {
                name: "ERROR",
                type_descriptor: "I",
                value: StaticFieldValue::Int(-1),
            },
            StaticFieldSpec {
                name: "ERROR_BAD_VALUE",
                type_descriptor: "I",
                value: StaticFieldValue::Int(ERROR_BAD_VALUE),
            },
            StaticFieldSpec {
                name: "ERROR_INVALID_OPERATION",
                type_descriptor: "I",
                value: StaticFieldValue::Int(-3),
            },
            StaticFieldSpec {
                name: "READ_BLOCKING",
                type_descriptor: "I",
                value: StaticFieldValue::Int(0),
            },
            StaticFieldSpec {
                name: "READ_NON_BLOCKING",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getMinBufferSize",
                proto: "(III)I",
                handler: get_min_buffer_size,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIIII)V",
                handler: init_legacy,
            },
            MethodSpec {
                name: "getState",
                proto: "()I",
                handler: get_state,
            },
            MethodSpec {
                name: "getRecordingState",
                proto: "()I",
                handler: get_recording_state,
            },
            MethodSpec {
                name: "getSampleRate",
                proto: "()I",
                handler: get_sample_rate,
            },
            MethodSpec {
                name: "getChannelCount",
                proto: "()I",
                handler: get_channel_count,
            },
            MethodSpec {
                name: "getAudioFormat",
                proto: "()I",
                handler: get_audio_format,
            },
            MethodSpec {
                name: "getChannelConfiguration",
                proto: "()I",
                handler: get_channel_configuration,
            },
            MethodSpec {
                name: "getAudioSessionId",
                proto: "()I",
                handler: get_audio_session_id,
            },
            MethodSpec {
                name: "startRecording",
                proto: "()V",
                handler: start_recording,
            },
            MethodSpec {
                name: "stop",
                proto: "()V",
                handler: stop_recording,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: release_record,
            },
            MethodSpec {
                name: "read",
                proto: "([BII)I",
                handler: read_bytes,
            },
            MethodSpec {
                name: "read",
                proto: "([BIII)I",
                handler: read_bytes,
            },
            MethodSpec {
                name: "read",
                proto: "([SII)I",
                handler: read_shorts,
            },
            MethodSpec {
                name: "read",
                proto: "([SIII)I",
                handler: read_shorts,
            },
            MethodSpec {
                name: "read",
                proto: "(Ljava/nio/ByteBuffer;I)I",
                handler: read_byte_buffer,
            },
            MethodSpec {
                name: "read",
                proto: "(Ljava/nio/ByteBuffer;II)I",
                handler: read_byte_buffer,
            },
            // cite: frameworks-base AudioRecord.java#registerAudioRecordingCallback, unregisterAudioRecordingCallback, getActiveRecordingConfiguration
            MethodSpec {
                name: "registerAudioRecordingCallback",
                proto: "(Ljava/util/concurrent/Executor;Landroid/media/AudioManager$AudioRecordingCallback;)V",
                handler: muxer_noop,
            },
            MethodSpec {
                name: "unregisterAudioRecordingCallback",
                proto: "(Landroid/media/AudioManager$AudioRecordingCallback;)V",
                handler: muxer_noop,
            },
            MethodSpec {
                name: "getActiveRecordingConfiguration",
                proto: "()Landroid/media/AudioRecordingConfiguration;",
                handler: return_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/AudioRecordingConfiguration;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaCodec$BufferInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            InstanceFieldSpec {
                name: "offset",
                type_descriptor: "I",
                default: default_int_zero,
                writable: true,
            },
            InstanceFieldSpec {
                name: "size",
                type_descriptor: "I",
                default: default_int_zero,
                writable: true,
            },
            InstanceFieldSpec {
                name: "presentationTimeUs",
                type_descriptor: "J",
                default: default_long_zero,
                writable: true,
            },
            InstanceFieldSpec {
                name: "flags",
                type_descriptor: "I",
                default: default_int_zero,
                writable: true,
            },
        ],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: buffer_info_init,
            },
            MethodSpec {
                name: "set",
                proto: "(IIJI)V",
                handler: buffer_info_set,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaMuxer;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base MediaMuxer.java#MediaMuxer, addTrack, start, writeSampleData, stop, release
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;I)V",
                handler: muxer_noop,
            },
            MethodSpec {
                name: "addTrack",
                proto: "(Landroid/media/MediaFormat;)I",
                handler: muxer_add_track,
            },
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: muxer_noop,
            },
            MethodSpec {
                name: "writeSampleData",
                proto: "(ILjava/nio/ByteBuffer;Landroid/media/MediaCodec$BufferInfo;)V",
                handler: muxer_noop,
            },
            MethodSpec {
                name: "stop",
                proto: "()V",
                handler: muxer_noop,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: muxer_noop,
            },
        ],
    },
];

fn default_int_zero(
    _ctx: &crate::framework::FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::Int(0))
}

fn default_long_zero(
    _ctx: &crate::framework::FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::Long(0))
}

fn record_field(name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/media/AudioRecord;".to_owned(),
        name: name.to_owned(),
        type_descriptor: "I".to_owned(),
    }
}

fn buffer_info_field(name: &str, type_descriptor: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/media/MediaCodec$BufferInfo;".to_owned(),
        name: name.to_owned(),
        type_descriptor: type_descriptor.to_owned(),
    }
}

fn channel_count_for_config(channel_config: i32) -> Option<i32> {
    match channel_config {
        CHANNEL_IN_MONO | 1 | 2 => Some(1),
        CHANNEL_IN_STEREO | 3 => Some(2),
        _ => None,
    }
}

fn bytes_per_sample_for_encoding(audio_format: i32) -> Option<i32> {
    match audio_format {
        ENCODING_PCM_8BIT => Some(1),
        ENCODING_PCM_16BIT => Some(2),
        ENCODING_PCM_FLOAT => Some(4),
        _ => None,
    }
}

// cite: frameworks-base AudioRecord.java#getMinBufferSize
fn get_min_buffer_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [DexValue::Int(sample_rate), DexValue::Int(channel_config), DexValue::Int(audio_format)],
    ) = call.args()
    else {
        return Ok(None);
    };
    if *sample_rate <= 0 {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let Some(channels) = channel_count_for_config(*channel_config) else {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    };
    let Some(bytes_per_sample) = bytes_per_sample_for_encoding(*audio_format) else {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    };
    let frame_size = channels * bytes_per_sample;
    let frames = (*sample_rate / 10).max(256);
    Ok(Some(DexExecutionResult::Int(frames * frame_size)))
}

// cite: frameworks-base AudioRecord.java#AudioRecord
fn init_legacy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [receiver, DexValue::Int(_source), DexValue::Int(sample_rate), DexValue::Int(channel_config), DexValue::Int(audio_format), DexValue::Int(buffer_size)],
    ) = call.args()
    else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let sample_rate = *sample_rate;
    let channel_config = *channel_config;
    let audio_format = *audio_format;
    let buffer_size = *buffer_size;
    let channels = channel_count_for_config(channel_config).unwrap_or(1);
    let initialized = sample_rate > 0 && buffer_size > 0;
    call.write_field(
        &receiver,
        &record_field("mState"),
        DexValue::Int(if initialized {
            STATE_INITIALIZED
        } else {
            STATE_UNINITIALIZED
        }),
    );
    call.write_field(
        &receiver,
        &record_field("mRecordingState"),
        DexValue::Int(RECORDSTATE_STOPPED),
    );
    call.write_field(
        &receiver,
        &record_field("mSampleRate"),
        DexValue::Int(sample_rate),
    );
    call.write_field(
        &receiver,
        &record_field("mChannelCount"),
        DexValue::Int(channels),
    );
    call.write_field(
        &receiver,
        &record_field("mChannelConfiguration"),
        DexValue::Int(channel_config),
    );
    call.write_field(
        &receiver,
        &record_field("mAudioFormat"),
        DexValue::Int(audio_format),
    );
    call.write_field(&receiver, &record_field("mSessionId"), DexValue::Int(1));
    Ok(Some(DexExecutionResult::Void))
}

fn read_int_field(call: &FrameworkCall<'_>, name: &str, default: i32) -> Option<i32> {
    let receiver = call.arg(0)?;
    Some(match call.read_field(receiver, &record_field(name)) {
        Some(DexValue::Int(v)) => v,
        _ => default,
    })
}

fn get_state(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mState", STATE_UNINITIALIZED).map(DexExecutionResult::Int))
}

fn get_recording_state(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mRecordingState", RECORDSTATE_STOPPED).map(DexExecutionResult::Int))
}

fn get_sample_rate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mSampleRate", 16_000).map(DexExecutionResult::Int))
}

fn get_channel_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mChannelCount", 1).map(DexExecutionResult::Int))
}

fn get_audio_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mAudioFormat", ENCODING_PCM_16BIT).map(DexExecutionResult::Int))
}

fn get_channel_configuration(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mChannelConfiguration", CHANNEL_IN_MONO).map(DexExecutionResult::Int))
}

fn get_audio_session_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(read_int_field(call, "mSessionId", 1).map(DexExecutionResult::Int))
}

// cite: frameworks-base AudioRecord.java#startRecording
fn start_recording(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let state = match call.read_field(&receiver, &record_field("mState")) {
        Some(DexValue::Int(v)) => v,
        _ => STATE_UNINITIALIZED,
    };
    if state != STATE_INITIALIZED {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalStateException;"),
        )));
    }
    call.write_field(
        &receiver,
        &record_field("mRecordingState"),
        DexValue::Int(RECORDSTATE_RECORDING),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioRecord.java#stop
fn stop_recording(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let state = match call.read_field(&receiver, &record_field("mState")) {
        Some(DexValue::Int(v)) => v,
        _ => STATE_UNINITIALIZED,
    };
    if state != STATE_INITIALIZED {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalStateException;"),
        )));
    }
    call.write_field(
        &receiver,
        &record_field("mRecordingState"),
        DexValue::Int(RECORDSTATE_STOPPED),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base AudioRecord.java#release
fn release_record(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    call.write_field(
        &receiver,
        &record_field("mRecordingState"),
        DexValue::Int(RECORDSTATE_STOPPED),
    );
    call.write_field(
        &receiver,
        &record_field("mState"),
        DexValue::Int(STATE_UNINITIALIZED),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn validate_read_mode(arg: Option<&DexValue>) -> bool {
    match arg {
        None => true,
        Some(DexValue::Int(mode)) => *mode == READ_BLOCKING || *mode == READ_NON_BLOCKING,
        _ => false,
    }
}

// cite: frameworks-base AudioRecord.java#read
fn read_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(buffer), Some(DexValue::Int(offset)), Some(DexValue::Int(size))) =
        (args.first(), args.get(1), args.get(2), args.get(3))
    else {
        return Ok(None);
    };
    if !validate_read_mode(args.get(4)) {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let init_state = match call.read_field(receiver, &record_field("mState")) {
        Some(DexValue::Int(v)) => v,
        _ => STATE_UNINITIALIZED,
    };
    if init_state != STATE_INITIALIZED {
        return Ok(Some(DexExecutionResult::Int(ERROR_INVALID_OPERATION)));
    }
    if matches!(buffer, DexValue::Null) || *offset < 0 || *size < 0 {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let Some(len) = call.vm().array_len(buffer) else {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    };
    let offset = *offset as usize;
    let count = *size as usize;
    if offset.checked_add(count).is_none_or(|end| end > len) {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let rec_state = match call.read_field(receiver, &record_field("mRecordingState")) {
        Some(DexValue::Int(v)) => v,
        _ => RECORDSTATE_STOPPED,
    };
    if rec_state != RECORDSTATE_RECORDING || count == 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let buffer = buffer.clone();
    for i in 0..count {
        let _ = call
            .vm()
            .write_array_value(&buffer, (offset + i) as i32, DexValue::Int(0));
    }
    Ok(Some(DexExecutionResult::Int(count as i32)))
}

// cite: frameworks-base AudioRecord.java#read
fn read_shorts(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(buffer), Some(DexValue::Int(offset)), Some(DexValue::Int(size))) =
        (args.first(), args.get(1), args.get(2), args.get(3))
    else {
        return Ok(None);
    };
    if !validate_read_mode(args.get(4)) {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let init_state = match call.read_field(receiver, &record_field("mState")) {
        Some(DexValue::Int(v)) => v,
        _ => STATE_UNINITIALIZED,
    };
    let audio_format = match call.read_field(receiver, &record_field("mAudioFormat")) {
        Some(DexValue::Int(v)) => v,
        _ => ENCODING_PCM_16BIT,
    };
    if init_state != STATE_INITIALIZED || audio_format == ENCODING_PCM_FLOAT {
        return Ok(Some(DexExecutionResult::Int(ERROR_INVALID_OPERATION)));
    }
    if matches!(buffer, DexValue::Null) || *offset < 0 || *size < 0 {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let Some(len) = call.vm().array_len(buffer) else {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    };
    let offset = *offset as usize;
    let count = *size as usize;
    if offset.checked_add(count).is_none_or(|end| end > len) {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let rec_state = match call.read_field(receiver, &record_field("mRecordingState")) {
        Some(DexValue::Int(v)) => v,
        _ => RECORDSTATE_STOPPED,
    };
    if rec_state != RECORDSTATE_RECORDING || count == 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let buffer = buffer.clone();
    for i in 0..count {
        let _ = call
            .vm()
            .write_array_value(&buffer, (offset + i) as i32, DexValue::Int(0));
    }
    Ok(Some(DexExecutionResult::Int(count as i32)))
}

// cite: frameworks-base AudioRecord.java#read
fn read_byte_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(buffer), Some(DexValue::Int(size))) =
        (args.first(), args.get(1), args.get(2))
    else {
        return Ok(None);
    };
    if !validate_read_mode(args.get(3)) {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let init_state = match call.read_field(receiver, &record_field("mState")) {
        Some(DexValue::Int(v)) => v,
        _ => STATE_UNINITIALIZED,
    };
    if init_state != STATE_INITIALIZED {
        return Ok(Some(DexExecutionResult::Int(ERROR_INVALID_OPERATION)));
    }
    if matches!(buffer, DexValue::Null) || *size < 0 {
        return Ok(Some(DexExecutionResult::Int(ERROR_BAD_VALUE)));
    }
    let rec_state = match call.read_field(receiver, &record_field("mRecordingState")) {
        Some(DexValue::Int(v)) => v,
        _ => RECORDSTATE_STOPPED,
    };
    let count = *size as usize;
    if rec_state != RECORDSTATE_RECORDING || count == 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }

    let buf_key = call.value_identity_key(buffer);
    let mut nio = call.vm().framework().nio.borrow_mut();
    let Some(nio_buf) = nio.buffers.get_mut(&buf_key) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if !nio_buf.direct {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let writable = count.min(nio_buf.remaining());
    let start = nio_buf.byte_offset + nio_buf.position;
    let mut data = nio_buf.storage.borrow_mut();
    let end = start.saturating_add(writable).min(data.len());
    let written = end.saturating_sub(start);
    data[start..end].fill(0);
    Ok(Some(DexExecutionResult::Int(written as i32)))
}

// cite: frameworks-base MediaCodec.java#BufferInfo
fn buffer_info_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    call.write_field(
        &receiver,
        &buffer_info_field("offset", "I"),
        DexValue::Int(0),
    );
    call.write_field(&receiver, &buffer_info_field("size", "I"), DexValue::Int(0));
    call.write_field(
        &receiver,
        &buffer_info_field("presentationTimeUs", "J"),
        DexValue::Long(0),
    );
    call.write_field(
        &receiver,
        &buffer_info_field("flags", "I"),
        DexValue::Int(0),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaCodec.java#BufferInfo, set
fn buffer_info_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, offset, size, pts, flags) = match args {
        [r, DexValue::Int(o), DexValue::Int(s), DexValue::Long(p), DexValue::Int(f)] => {
            (r.clone(), *o, *s, *p, *f)
        }
        [r, DexValue::Int(o), DexValue::Int(s), DexValue::Long(p), DexValue::Long(_), DexValue::Int(f)] => {
            (r.clone(), *o, *s, *p, *f)
        }
        _ => return Ok(None),
    };
    call.write_field(
        &receiver,
        &buffer_info_field("offset", "I"),
        DexValue::Int(offset),
    );
    call.write_field(
        &receiver,
        &buffer_info_field("size", "I"),
        DexValue::Int(size),
    );
    call.write_field(
        &receiver,
        &buffer_info_field("presentationTimeUs", "J"),
        DexValue::Long(pts),
    );
    call.write_field(
        &receiver,
        &buffer_info_field("flags", "I"),
        DexValue::Int(flags),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn muxer_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaMuxer.java#addTrack
fn muxer_add_track(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/media/MediaMuxer;".to_owned(),
        name: "mNextTrackIndex".to_owned(),
        type_descriptor: "I".to_owned(),
    };
    let next = match call.read_field(&receiver, &field) {
        Some(DexValue::Int(v)) => v,
        _ => 0,
    };
    call.write_field(&receiver, &field, DexValue::Int(next + 1));
    Ok(Some(DexExecutionResult::Int(next)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}
