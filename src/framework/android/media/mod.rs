pub(crate) mod audio_manager;
pub(crate) mod audio_track;
pub(crate) mod media_player;
pub(crate) mod sound_pool;

use crate::audio::{decode_audio_bytes, DecodedClip};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::FrameworkCall;

pub(crate) fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call.arg(0).cloned().map(DexExecutionResult::Value))
}

pub(crate) fn ext_hint_from_path(path: &str) -> Option<&str> {
    path.rsplit('.').next().filter(|ext| ext.len() <= 8)
}

pub(crate) fn dex_value_as_f32(value: &DexValue, fallback: f32) -> f32 {
    match value {
        DexValue::Float(v) => *v,
        DexValue::Int(bits) => f32::from_bits(*bits as u32),
        _ => fallback,
    }
}

pub(crate) fn unpack_two_longs(args: &[DexValue]) -> Option<(i64, i64)> {
    match args {
        [DexValue::Long(a_lo), DexValue::Long(a_hi), DexValue::Long(b_lo), DexValue::Long(b_hi)]
            if a_lo == a_hi && b_lo == b_hi =>
        {
            Some((*a_lo, *b_lo))
        }
        [a, b] => Some((dex_value_as_i64(a)?, dex_value_as_i64(b)?)),
        _ => None,
    }
}

fn dex_value_as_i64(value: &DexValue) -> Option<i64> {
    match value {
        DexValue::Long(v) => Some(*v),
        DexValue::Int(v) => Some(i64::from(*v)),
        _ => None,
    }
}

pub(crate) fn slice_fd_bytes(bytes: &[u8], offset: i64, length: i64) -> &[u8] {
    let start = offset.max(0) as usize;
    if start >= bytes.len() {
        return &[];
    }
    if length < 0 {
        return &bytes[start..];
    }
    let end = start.saturating_add(length as usize).min(bytes.len());
    &bytes[start..end]
}

pub(crate) fn decode_from_asset_fd(
    call: &FrameworkCall<'_>,
    afd: &DexValue,
) -> Option<DecodedClip> {
    let key = call.value_identity_key(afd);
    let state = call.resources().asset_fds.get(&key).cloned()?;
    decode_audio_bytes(&state.bytes, ext_hint_from_path(&state.asset_path))
}

pub(crate) fn decode_from_file_descriptor(
    call: &FrameworkCall<'_>,
    fd: &DexValue,
    offset: i64,
    length: i64,
) -> Option<DecodedClip> {
    let key = call.value_identity_key(fd);
    let state = call.resources().file_descriptors.get(&key).cloned()?;
    let slice = slice_fd_bytes(&state.bytes, offset, length);
    decode_audio_bytes(slice, ext_hint_from_path(&state.asset_path))
}

pub(crate) fn decode_from_raw_resource(
    call: &FrameworkCall<'_>,
    res_id: i32,
) -> Result<Option<DecodedClip>> {
    let Some((path, bytes)) = call.vm().read_raw_resource_with_path(res_id)? else {
        return Ok(None);
    };
    Ok(decode_audio_bytes(&bytes, ext_hint_from_path(&path)))
}

pub(crate) fn decode_from_path(call: &FrameworkCall<'_>, path: &str) -> Option<DecodedClip> {
    let ext = ext_hint_from_path(path);
    if let Some(fs) = call.vm().guest_filesystem() {
        if let Ok(resolved) = fs.resolve(
            path,
            crate::external_storage::ExternalStorageAccess::Read,
            call.vm().external_storage_policy(),
        ) {
            if let Ok(bytes) = resolved.read() {
                return decode_audio_bytes(&bytes, ext);
            }
        }
    }
    if let Some(apk) = call.vm().cached_apk() {
        let stripped = path.trim_start_matches('/');
        if let Ok(Some(bytes)) = apk.read_optional_file(stripped) {
            return decode_audio_bytes(&bytes, ext);
        }
        let asset = format!("assets/{stripped}");
        if let Ok(Some(bytes)) = apk.read_optional_file(&asset) {
            return decode_audio_bytes(&bytes, ext);
        }
    }
    None
}
