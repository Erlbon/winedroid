use std::rc::Rc;

pub const DIRECT_CALL_MAX_REGS: u16 = 48;

pub(crate) const ARRAY_KIND_NONE: u8 = 0;
pub(crate) const ARRAY_KIND_INT: u8 = 1;
pub(crate) const ARRAY_KIND_LONG: u8 = 2;
pub(crate) const ARRAY_KIND_OBJECT: u8 = 3;

pub(crate) const INVOKE_CACHE_EMPTY: u32 = u32::MAX - 1;
pub(crate) const INVOKE_CACHE_DIRECT: u32 = u32::MAX;
pub(crate) const INVOKE_CACHE_FAST_BUILTIN: u32 = u32::MAX - 2;
pub(crate) const INVOKE_CACHE_NULL_ASSERT: u32 = u32::MAX - 3;
pub(crate) const INVOKE_CACHE_NOOP_VOID: u32 = u32::MAX - 4;
pub(crate) const DIRECT_INVOKE_MAX_ARGS: usize = 6;

// cite: art stack_map.h#StackMap, InlineInfo
// cite: art code_generator.cc#RecordPcInfo, EmitEnvironment
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumePoint {
    pub method_index: u32,
    pub declaring_class_descriptor: Option<Rc<str>>,
    pub dex_pc: usize,
    pub reg_base: u16,
    pub reg_count: u16,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct JitArrayHeader {
    pub(crate) data: *mut u8,
    pub(crate) tags: *mut u8,
    pub(crate) len: u32,
    pub(crate) kind: u8,
}

impl Default for JitArrayHeader {
    fn default() -> Self {
        Self {
            data: std::ptr::null_mut(),
            tags: std::ptr::null_mut(),
            len: 0,
            kind: ARRAY_KIND_NONE,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct JitObjectHeader {
    pub(crate) tags: *mut u8,
    pub(crate) words: *mut u64,
    pub(crate) layout: u32,
    pub(crate) len: u32,
}

impl Default for JitObjectHeader {
    fn default() -> Self {
        Self {
            tags: std::ptr::null_mut(),
            words: std::ptr::null_mut(),
            layout: u32::MAX,
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct JitHeapView {
    pub(crate) objects_ptr: *const JitObjectHeader,
    pub(crate) objects_len: usize,
    pub(crate) arrays_ptr: *const JitArrayHeader,
    pub(crate) arrays_len: usize,
}

impl Default for JitHeapView {
    fn default() -> Self {
        Self {
            objects_ptr: std::ptr::null(),
            objects_len: 0,
            arrays_ptr: std::ptr::null(),
            arrays_len: 0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct JitFieldCacheSlot {
    pub(crate) layout: u32,
    pub(crate) slot: u32,
}

impl Default for JitFieldCacheSlot {
    fn default() -> Self {
        Self {
            layout: u32::MAX - 1,
            slot: u32::MAX,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct JitInvokeCacheSlot {
    pub(crate) expected_layout: u32,
    pub(crate) register_count: u16,
    pub(crate) first_param_reg: u16,
    pub(crate) direct_safe: u8,
    pub(crate) arg_count: u8,
    pub(crate) is_virtual: u8,
    pub(crate) _pad: u8,
    pub(crate) pc: u32,
    pub(crate) arg_regs: [u16; DIRECT_INVOKE_MAX_ARGS],
    pub(crate) entry: *const u8,
    pub(crate) callee_field_caches: *const JitFieldCacheSlot,
    pub(crate) callee_invoke_caches: *const JitInvokeCacheSlot,
    pub(crate) target: *const std::ffi::c_void,
}

impl JitInvokeCacheSlot {
    #[allow(dead_code)]
    pub(crate) fn with_site(pc: u32, is_virtual: bool, args: &[u16]) -> Self {
        let mut arg_regs = [0u16; DIRECT_INVOKE_MAX_ARGS];
        let count = args.len().min(DIRECT_INVOKE_MAX_ARGS);
        arg_regs[..count].copy_from_slice(&args[..count]);
        Self {
            expected_layout: INVOKE_CACHE_EMPTY,
            register_count: 0,
            first_param_reg: 0,
            direct_safe: 0,
            arg_count: u8::try_from(args.len()).unwrap_or(u8::MAX),
            is_virtual: u8::from(is_virtual),
            _pad: 0,
            pc,
            arg_regs,
            entry: std::ptr::null(),
            callee_field_caches: std::ptr::null(),
            callee_invoke_caches: std::ptr::null(),
            target: std::ptr::null(),
        }
    }
}

impl Default for JitInvokeCacheSlot {
    fn default() -> Self {
        Self {
            expected_layout: INVOKE_CACHE_EMPTY,
            register_count: 0,
            first_param_reg: 0,
            direct_safe: 0,
            arg_count: 0,
            is_virtual: 0,
            _pad: 0,
            pc: 0,
            arg_regs: [0; DIRECT_INVOKE_MAX_ARGS],
            entry: std::ptr::null(),
            callee_field_caches: std::ptr::null(),
            callee_invoke_caches: std::ptr::null(),
            target: std::ptr::null(),
        }
    }
}
