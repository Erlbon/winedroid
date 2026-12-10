use std::collections::HashMap;
use std::io::Cursor;
use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::{MediaExtractorEntry, NioBuffer, NioBufferKind};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_FINAL,
    ACC_PUBLIC,
};
use crate::media::MediaExtractorReader;

use super::{
    resolve_asset_fd_slice, resolve_file_descriptor_slice, resolve_path_slice, throw_io_exception,
    unpack_two_longs,
};

const SEEK_TO_PREVIOUS_SYNC: i32 = 0;
const SEEK_TO_NEXT_SYNC: i32 = 1;
const SEEK_TO_CLOSEST_SYNC: i32 = 2;
const SAMPLE_FLAG_SYNC: i32 = 1;
const SAMPLE_FLAG_ENCRYPTED: i32 = 2;
const SAMPLE_FLAG_PARTIAL_FRAME: i32 = 4;

// cite: frameworks-base MediaExtractor.java#MediaExtractor, setDataSource, getTrackCount, getTrackFormat, selectTrack, unselectTrack, seekTo, advance, readSampleData, getSampleTrackIndex, getSampleTime, getSampleSize, getSampleFlags, getCachedDuration, hasCacheReachedEndOfStream, release
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/media/MediaExtractor;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[
        StaticFieldSpec {
            name: "SEEK_TO_PREVIOUS_SYNC",
            type_descriptor: "I",
            value: StaticFieldValue::Int(SEEK_TO_PREVIOUS_SYNC),
        },
        StaticFieldSpec {
            name: "SEEK_TO_NEXT_SYNC",
            type_descriptor: "I",
            value: StaticFieldValue::Int(SEEK_TO_NEXT_SYNC),
        },
        StaticFieldSpec {
            name: "SEEK_TO_CLOSEST_SYNC",
            type_descriptor: "I",
            value: StaticFieldValue::Int(SEEK_TO_CLOSEST_SYNC),
        },
        StaticFieldSpec {
            name: "SAMPLE_FLAG_SYNC",
            type_descriptor: "I",
            value: StaticFieldValue::Int(SAMPLE_FLAG_SYNC),
        },
        StaticFieldSpec {
            name: "SAMPLE_FLAG_ENCRYPTED",
            type_descriptor: "I",
            value: StaticFieldValue::Int(SAMPLE_FLAG_ENCRYPTED),
        },
        StaticFieldSpec {
            name: "SAMPLE_FLAG_PARTIAL_FRAME",
            type_descriptor: "I",
            value: StaticFieldValue::Int(SAMPLE_FLAG_PARTIAL_FRAME),
        },
    ],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: extractor_init,
        },
        MethodSpec {
            name: "setDataSource",
            proto: "(Ljava/lang/String;)V",
            handler: extractor_set_data_source_path,
        },
        MethodSpec {
            name: "setDataSource",
            proto: "(Ljava/lang/String;Ljava/util/Map;)V",
            handler: extractor_set_data_source_path,
        },
        MethodSpec {
            name: "setDataSource",
            proto: "(Ljava/io/FileDescriptor;)V",
            handler: extractor_set_data_source_fd,
        },
        MethodSpec {
            name: "setDataSource",
            proto: "(Ljava/io/FileDescriptor;JJ)V",
            handler: extractor_set_data_source_fd_range,
        },
        MethodSpec {
            name: "setDataSource",
            proto: "(Landroid/content/res/AssetFileDescriptor;)V",
            handler: extractor_set_data_source_afd,
        },
        MethodSpec {
            name: "setDataSource",
            proto: "(Landroid/content/Context;Landroid/net/Uri;Ljava/util/Map;)V",
            handler: extractor_set_data_source_uri,
        },
        MethodSpec {
            name: "getTrackCount",
            proto: "()I",
            handler: extractor_get_track_count,
        },
        MethodSpec {
            name: "getTrackFormat",
            proto: "(I)Landroid/media/MediaFormat;",
            handler: extractor_get_track_format,
        },
        MethodSpec {
            name: "selectTrack",
            proto: "(I)V",
            handler: extractor_select_track,
        },
        MethodSpec {
            name: "unselectTrack",
            proto: "(I)V",
            handler: extractor_unselect_track,
        },
        MethodSpec {
            name: "readSampleData",
            proto: "(Ljava/nio/ByteBuffer;I)I",
            handler: extractor_read_sample_data,
        },
        MethodSpec {
            name: "getSampleTrackIndex",
            proto: "()I",
            handler: extractor_get_sample_track_index,
        },
        MethodSpec {
            name: "getSampleTime",
            proto: "()J",
            handler: extractor_get_sample_time,
        },
        MethodSpec {
            name: "getSampleSize",
            proto: "()J",
            handler: extractor_get_sample_size,
        },
        MethodSpec {
            name: "getSampleFlags",
            proto: "()I",
            handler: extractor_get_sample_flags,
        },
        MethodSpec {
            name: "advance",
            proto: "()Z",
            handler: extractor_advance,
        },
        MethodSpec {
            name: "seekTo",
            proto: "(JI)V",
            handler: extractor_seek_to,
        },
        MethodSpec {
            name: "getCachedDuration",
            proto: "()J",
            handler: extractor_get_cached_duration,
        },
        MethodSpec {
            name: "hasCacheReachedEndOfStream",
            proto: "()Z",
            handler: extractor_has_cache_reached_eos,
        },
        MethodSpec {
            name: "release",
            proto: "()V",
            handler: extractor_release,
        },
    ],
}];

fn throw_exception(
    call: &FrameworkCall<'_>,
    descriptor: &str,
    message: &str,
) -> DexExecutionResult {
    let exception = call.alloc_object(descriptor);
    let detail_field = DexFieldId {
        class_descriptor: "Ljava/lang/Throwable;".to_owned(),
        name: "detailMessage".to_owned(),
        type_descriptor: "Ljava/lang/String;".to_owned(),
    };
    let _ = call.write_field(
        &exception,
        &detail_field,
        DexValue::String(Rc::from(message)),
    );
    DexExecutionResult::Throw(exception)
}

fn allocate_byte_buffer_with_bytes(call: &mut FrameworkCall<'_>, bytes: &[u8]) -> DexValue {
    let obj = call
        .vm()
        .allocate_object("Ljava/nio/ByteBuffer;".to_owned());
    let key = call.value_identity_key(&obj);
    let mut nio_buf = NioBuffer::allocate(NioBufferKind::Byte, bytes.len(), true);
    nio_buf.storage.borrow_mut().copy_from_slice(bytes);
    nio_buf.position = 0;
    nio_buf.limit = bytes.len();
    call.vm()
        .framework()
        .nio
        .borrow_mut()
        .buffers
        .insert(key, nio_buf);
    obj
}

fn open_extractor_bytes(
    call: &mut FrameworkCall<'_>,
    receiver: &DexValue,
    bytes: Vec<u8>,
) -> Result<Option<DexExecutionResult>> {
    let key = call.value_identity_key(receiver);
    let reader = match MediaExtractorReader::open(Cursor::new(bytes)) {
        Ok(reader) => reader,
        Err(err) => {
            return Ok(Some(throw_io_exception(
                call,
                &format!("MediaExtractor failed to instantiate extractor: {err}"),
            )));
        }
    };
    let mut audio = call.vm().framework().audio.borrow_mut();
    if let Some(entry) = audio.media_extractors.get_mut(&key) {
        if entry.released {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalStateException;",
                "MediaExtractor already released",
            )));
        }
        entry.reader = Some(reader);
    } else {
        audio.media_extractors.insert(
            key,
            MediaExtractorEntry {
                reader: Some(reader),
                released: false,
            },
        );
    }
    Ok(Some(DexExecutionResult::Void))
}

fn extract_slice_bytes(
    bytes: &[u8],
    offset: i64,
    length: i64,
) -> std::result::Result<Vec<u8>, &'static str> {
    if offset < 0 {
        return Err("offset must be non-negative");
    }
    let start = usize::try_from(offset)
        .unwrap_or(bytes.len())
        .min(bytes.len());
    let end = if length < 0 {
        bytes.len()
    } else {
        let len = usize::try_from(length).unwrap_or(bytes.len());
        start.saturating_add(len).min(bytes.len())
    };
    Ok(bytes[start..end].to_vec())
}

// cite: frameworks-base MediaExtractor.java#MediaExtractor
fn extractor_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_extractors
        .insert(
            key,
            MediaExtractorEntry {
                reader: None,
                released: false,
            },
        );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaExtractor.java#setDataSource
fn extractor_set_data_source_path(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(path_arg)) = (args.first().cloned(), args.get(1).cloned()) else {
        return Ok(None);
    };
    if matches!(path_arg, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "path must not be null",
        )));
    }
    let Some(path) = call.vm().string_text(&path_arg) else {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            "invalid path",
        )));
    };
    let Some((slice, _)) = resolve_path_slice(call, &path) else {
        return Ok(Some(throw_io_exception(
            call,
            &format!("MediaExtractor setDataSource failed for path: {path}"),
        )));
    };
    open_extractor_bytes(call, &receiver, slice.as_slice().to_vec())
}

fn resolve_fd_bytes(
    call: &FrameworkCall<'_>,
    fd_arg: &DexValue,
    offset: i64,
    length: i64,
) -> std::result::Result<Option<Vec<u8>>, &'static str> {
    if let Some((slice, _)) = resolve_file_descriptor_slice(call, fd_arg, offset, length) {
        return Ok(Some(slice.as_slice().to_vec()));
    }
    let fd_key = call.value_identity_key(fd_arg);
    if let Some(guest_path) = call.resources().writable_fd_paths.get(&fd_key).cloned() {
        if let Some((slice, _)) = resolve_path_slice(call, &guest_path) {
            return extract_slice_bytes(slice.as_slice(), offset, length).map(Some);
        }
    }
    Ok(None)
}

// cite: frameworks-base MediaExtractor.java#setDataSource
fn extractor_set_data_source_fd(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, fd_arg]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let fd_arg = fd_arg.clone();
    if matches!(fd_arg, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "fd must not be null",
        )));
    }
    match resolve_fd_bytes(call, &fd_arg, 0, i64::MAX) {
        Ok(Some(bytes)) => open_extractor_bytes(call, &receiver, bytes),
        Ok(None) => Ok(Some(throw_io_exception(
            call,
            "MediaExtractor setDataSource(FileDescriptor) failed",
        ))),
        Err(msg) => Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            msg,
        ))),
    }
}

// cite: frameworks-base MediaExtractor.java#setDataSource
fn extractor_set_data_source_fd_range(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(fd_arg)) = (args.first().cloned(), args.get(1).cloned()) else {
        return Ok(None);
    };
    let Some((offset, length)) = unpack_two_longs(&args[2..]) else {
        return Ok(None);
    };
    if matches!(fd_arg, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "fd must not be null",
        )));
    }
    match resolve_fd_bytes(call, &fd_arg, offset, length) {
        Ok(Some(bytes)) => open_extractor_bytes(call, &receiver, bytes),
        Ok(None) => Ok(Some(throw_io_exception(
            call,
            "MediaExtractor setDataSource(FileDescriptor, long, long) failed",
        ))),
        Err(msg) => Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            msg,
        ))),
    }
}

// cite: frameworks-base MediaExtractor.java#setDataSource
fn extractor_set_data_source_afd(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, afd_arg]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let afd_arg = afd_arg.clone();
    if matches!(afd_arg, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "afd must not be null",
        )));
    }
    let Some((slice, _)) = resolve_asset_fd_slice(call, &afd_arg) else {
        return Ok(Some(throw_io_exception(
            call,
            "MediaExtractor setDataSource(AssetFileDescriptor) failed",
        )));
    };
    open_extractor_bytes(call, &receiver, slice.as_slice().to_vec())
}

// cite: frameworks-base MediaExtractor.java#setDataSource
fn extractor_set_data_source_uri(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (Some(receiver), Some(context_arg), Some(uri_arg)) = (
        args.first().cloned(),
        args.get(1).cloned(),
        args.get(2).cloned(),
    ) else {
        return Ok(None);
    };
    if matches!(context_arg, DexValue::Null) || matches!(uri_arg, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "context and uri must not be null",
        )));
    }
    let uri_field = crate::framework::android::view::impls::helpers::uri_string_field();
    let uri_str = call
        .read_field(&uri_arg, &uri_field)
        .and_then(|v| call.vm().string_text(&v))
        .or_else(|| call.vm().string_text(&uri_arg));
    let Some(uri_str) = uri_str else {
        return Ok(Some(throw_io_exception(
            call,
            "MediaExtractor setDataSource(Uri) invalid URI",
        )));
    };
    let path = uri_str.strip_prefix("file://").unwrap_or(&uri_str);
    let Some((slice, _)) = resolve_path_slice(call, path) else {
        return Ok(Some(throw_io_exception(
            call,
            &format!("MediaExtractor setDataSource(Uri) failed for: {uri_str}"),
        )));
    };
    open_extractor_bytes(call, &receiver, slice.as_slice().to_vec())
}

// cite: frameworks-base MediaExtractor.java#getTrackCount
fn extractor_get_track_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let audio = call.vm().framework().audio.borrow();
    let Some(entry) = audio.media_extractors.get(&key) else {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor already released",
        )));
    };
    if entry.released {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor already released",
        )));
    }
    let count = entry
        .reader
        .as_ref()
        .map_or(0, |reader| reader.tracks().len() as i32);
    Ok(Some(DexExecutionResult::Int(count)))
}

// cite: frameworks-base MediaExtractor.java#getTrackFormat
fn extractor_get_track_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let index = *index;
    let key = call.value_identity_key(receiver);
    let track = {
        let audio = call.vm().framework().audio.borrow();
        let Some(entry) = audio.media_extractors.get(&key) else {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalStateException;",
                "MediaExtractor already released",
            )));
        };
        if entry.released {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalStateException;",
                "MediaExtractor already released",
            )));
        }
        let Some(reader) = entry.reader.as_ref() else {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalStateException;",
                "MediaExtractor data source not set",
            )));
        };
        let Some(idx) = usize::try_from(index).ok() else {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalArgumentException;",
                "track index out of range",
            )));
        };
        let Some(info) = reader.tracks().get(idx).cloned() else {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalArgumentException;",
                "track index out of range",
            )));
        };
        info
    };

    let mut map: HashMap<String, DexValue> = HashMap::new();
    map.insert("mime".to_owned(), DexValue::String(Rc::from(track.mime)));
    if track.duration_us > 0 {
        map.insert("durationUs".to_owned(), DexValue::Long(track.duration_us));
    }
    if track.max_input_size > 0 {
        map.insert(
            "max-input-size".to_owned(),
            DexValue::Int(track.max_input_size),
        );
    }
    if track.is_audio {
        if track.sample_rate > 0 {
            map.insert("sample-rate".to_owned(), DexValue::Int(track.sample_rate));
        }
        if track.channels > 0 {
            map.insert("channel-count".to_owned(), DexValue::Int(track.channels));
        }
        if track.bit_rate > 0 {
            map.insert("bitrate".to_owned(), DexValue::Int(track.bit_rate));
        }
    }
    map.insert("track-id".to_owned(), DexValue::Int(track.track_index + 1));
    if !track.csd0.is_empty() {
        let csd_buf = allocate_byte_buffer_with_bytes(call, &track.csd0);
        map.insert("csd-0".to_owned(), csd_buf);
    }

    let fmt_obj = call
        .vm()
        .allocate_object("Landroid/media/MediaFormat;".to_owned());
    let fmt_key = call.value_identity_key(&fmt_obj);
    call.vm()
        .framework()
        .audio
        .borrow_mut()
        .media_formats
        .insert(fmt_key, map);
    Ok(Some(DexExecutionResult::Value(fmt_obj)))
}

// cite: frameworks-base MediaExtractor.java#selectTrack
fn extractor_select_track(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let index = *index;
    let key = call.value_identity_key(receiver);
    let mut audio = call.vm().framework().audio.borrow_mut();
    let Some(entry) = audio.media_extractors.get_mut(&key) else {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor already released",
        )));
    };
    if entry.released {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor already released",
        )));
    }
    let Some(reader) = entry.reader.as_mut() else {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor data source not set",
        )));
    };
    if let Err(err) = reader.select_track(index) {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            &err.to_string(),
        )));
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaExtractor.java#unselectTrack
fn extractor_unselect_track(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let index = *index;
    let key = call.value_identity_key(receiver);
    let mut audio = call.vm().framework().audio.borrow_mut();
    let Some(entry) = audio.media_extractors.get_mut(&key) else {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor already released",
        )));
    };
    if entry.released {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor already released",
        )));
    }
    let Some(reader) = entry.reader.as_mut() else {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalStateException;",
            "MediaExtractor data source not set",
        )));
    };
    if let Err(err) = reader.unselect_track(index) {
        drop(audio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            &err.to_string(),
        )));
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaExtractor.java#readSampleData
fn extractor_read_sample_data(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, buf_arg, DexValue::Int(offset)]) = call.args() else {
        return Ok(None);
    };
    if matches!(buf_arg, DexValue::Null) {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/NullPointerException;",
            "byteBuf must not be null",
        )));
    }
    let offset = *offset;
    let Ok(copy_offset) = usize::try_from(offset) else {
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            "offset must be non-negative",
        )));
    };
    let key = call.value_identity_key(receiver);
    let buf_key = call.value_identity_key(buf_arg);
    let sample_bytes = {
        let audio = call.vm().framework().audio.borrow();
        let Some(entry) = audio.media_extractors.get(&key) else {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalStateException;",
                "MediaExtractor already released",
            )));
        };
        if entry.released {
            drop(audio);
            return Ok(Some(throw_exception(
                call,
                "Ljava/lang/IllegalStateException;",
                "MediaExtractor already released",
            )));
        }
        entry
            .reader
            .as_ref()
            .and_then(|reader| reader.current_sample())
            .map(|sample| sample.bytes.clone())
    };
    let Some(bytes) = sample_bytes else {
        return Ok(Some(DexExecutionResult::Int(-1)));
    };
    let mut nio = call.vm().framework().nio.borrow_mut();
    let Some(dst) = nio.buffers.get_mut(&buf_key) else {
        drop(nio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            "invalid destination ByteBuffer",
        )));
    };
    let Some(end) = copy_offset.checked_add(bytes.len()) else {
        drop(nio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            "buffer offset overflow",
        )));
    };
    if end > dst.capacity {
        drop(nio);
        return Ok(Some(throw_exception(
            call,
            "Ljava/lang/IllegalArgumentException;",
            "destination ByteBuffer too small for sample",
        )));
    }
    let mut storage = dst.storage.borrow_mut();
    let start = dst.byte_offset + copy_offset;
    let abs_end = dst.byte_offset + end;
    storage[start..abs_end].copy_from_slice(&bytes);
    dst.position = copy_offset;
    dst.limit = end;
    Ok(Some(DexExecutionResult::Int(bytes.len() as i32)))
}

// cite: frameworks-base MediaExtractor.java#getSampleTrackIndex
fn extractor_get_sample_track_index(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let audio = call.vm().framework().audio.borrow();
    let idx = audio
        .media_extractors
        .get(&key)
        .filter(|e| !e.released)
        .and_then(|e| e.reader.as_ref())
        .and_then(|r| r.current_sample())
        .map_or(-1, |s| s.track_index);
    Ok(Some(DexExecutionResult::Int(idx)))
}

// cite: frameworks-base MediaExtractor.java#getSampleTime
fn extractor_get_sample_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let audio = call.vm().framework().audio.borrow();
    let pts = audio
        .media_extractors
        .get(&key)
        .filter(|e| !e.released)
        .and_then(|e| e.reader.as_ref())
        .and_then(|r| r.current_sample())
        .map_or(-1, |s| s.pts_us);
    Ok(Some(DexExecutionResult::Value(DexValue::Long(pts))))
}

// cite: frameworks-base MediaExtractor.java#getSampleSize
fn extractor_get_sample_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let audio = call.vm().framework().audio.borrow();
    let size = audio
        .media_extractors
        .get(&key)
        .filter(|e| !e.released)
        .and_then(|e| e.reader.as_ref())
        .and_then(|r| r.current_sample())
        .map_or(-1, |s| s.bytes.len() as i64);
    Ok(Some(DexExecutionResult::Value(DexValue::Long(size))))
}

// cite: frameworks-base MediaExtractor.java#getSampleFlags
fn extractor_get_sample_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let audio = call.vm().framework().audio.borrow();
    let flags = audio
        .media_extractors
        .get(&key)
        .filter(|e| !e.released)
        .and_then(|e| e.reader.as_ref())
        .and_then(|r| r.current_sample())
        .map_or(-1, |s| if s.is_sync { SAMPLE_FLAG_SYNC } else { 0 });
    Ok(Some(DexExecutionResult::Int(flags)))
}

// cite: frameworks-base MediaExtractor.java#advance
fn extractor_advance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut audio = call.vm().framework().audio.borrow_mut();
    let Some(entry) = audio.media_extractors.get_mut(&key) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if entry.released {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let Some(reader) = entry.reader.as_mut() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let advanced = reader.advance().unwrap_or(false);
    Ok(Some(DexExecutionResult::Int(i32::from(advanced))))
}

// cite: frameworks-base MediaExtractor.java#seekTo
fn extractor_seek_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, time_us, mode) = match args {
        [r, DexValue::Long(t), DexValue::Int(m)] => (r, *t, *m),
        [r, DexValue::Long(t), DexValue::Long(_), DexValue::Int(m)] => (r, *t, *m),
        _ => return Ok(None),
    };
    let key = call.value_identity_key(receiver);
    let mut audio = call.vm().framework().audio.borrow_mut();
    let Some(entry) = audio.media_extractors.get_mut(&key) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if entry.released {
        return Ok(Some(DexExecutionResult::Void));
    }
    if let Some(reader) = entry.reader.as_mut() {
        let _ = reader.seek_to(time_us, mode);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaExtractor.java#getCachedDuration
fn extractor_get_cached_duration(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Long(-1))))
}

// cite: frameworks-base MediaExtractor.java#hasCacheReachedEndOfStream
fn extractor_has_cache_reached_eos(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base MediaExtractor.java#release
fn extractor_release(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call
        .vm()
        .framework()
        .audio
        .borrow_mut()
        .media_extractors
        .get_mut(&key)
    {
        entry.reader = None;
        entry.released = true;
    }
    Ok(Some(DexExecutionResult::Void))
}
