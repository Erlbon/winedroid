use std::cell::{Ref, RefMut};

use crate::config::DisplaySize;
use crate::dex::{DexFieldId, DexMethodId};
use crate::dex_interpreter::{DexInvocation, DexValue};

use super::state::{
    AppState, CollectionState, GraphicsState, IoNetState, ResourcesState, StorageState, TextState,
    ViewState,
};

#[allow(dead_code)]
pub(crate) struct FrameworkFieldContext<'a> {
    display_size: DisplaySize,
    _marker: std::marker::PhantomData<&'a ()>,
}

#[allow(dead_code)]
impl<'a> FrameworkFieldContext<'a> {
    pub(crate) fn new(display_size: DisplaySize) -> Self {
        Self {
            display_size,
            _marker: std::marker::PhantomData,
        }
    }

    pub(crate) fn display_size(&self) -> DisplaySize {
        self.display_size
    }
}

#[allow(dead_code)]
pub(crate) struct FrameworkCall<'a> {
    program: &'a crate::dex_run::DexProgram,
    method: &'a DexMethodId,
    invocation: Option<&'a DexInvocation>,
    depth: usize,
    caller_class: Option<&'a str>,
}

#[allow(dead_code)]
impl<'a> FrameworkCall<'a> {
    pub(crate) fn new(
        program: &'a crate::dex_run::DexProgram,
        method: &'a DexMethodId,
        invocation: Option<&'a DexInvocation>,
        depth: usize,
        caller_class: Option<&'a str>,
    ) -> Self {
        Self {
            program,
            method,
            invocation,
            depth,
            caller_class,
        }
    }

    #[inline]
    pub(crate) fn method(&self) -> &'a DexMethodId {
        self.method
    }

    #[inline]
    pub(crate) fn invocation(&self) -> Option<&'a DexInvocation> {
        self.invocation
    }

    #[inline]
    pub(crate) fn args(&self) -> Option<&'a [DexValue]> {
        Some(self.invocation?.arguments.as_slice())
    }

    #[inline]
    pub(crate) fn arg(&self, index: usize) -> Option<&'a DexValue> {
        self.invocation?.arguments.get(index)
    }

    #[inline]
    pub(crate) fn depth(&self) -> usize {
        self.depth
    }

    #[inline]
    pub(crate) fn caller_class(&self) -> Option<&'a str> {
        self.caller_class
    }

    #[inline]
    pub(crate) fn alloc_object(&self, class_descriptor: &str) -> DexValue {
        self.program.fw_alloc_object(class_descriptor)
    }

    #[inline]
    pub(crate) fn alloc_filled_array(
        &self,
        class_descriptor: &str,
        values: Vec<DexValue>,
    ) -> DexValue {
        self.program.fw_alloc_filled_array(class_descriptor, values)
    }

    #[inline]
    pub(crate) fn read_field(&self, object: &DexValue, field: &DexFieldId) -> Option<DexValue> {
        self.program.fw_read_field(object, field)
    }

    #[inline]
    pub(crate) fn write_field(
        &self,
        object: &DexValue,
        field: &DexFieldId,
        value: DexValue,
    ) -> bool {
        self.program.fw_write_field(object, field, value)
    }

    #[inline]
    pub(crate) fn remove_field(&self, object: &DexValue, field: &DexFieldId) {
        self.program.fw_remove_field(object, field);
    }

    #[inline]
    pub(crate) fn char_sequence_text(&self, value: &DexValue) -> Option<String> {
        self.program.fw_char_sequence_text(value)
    }

    #[inline]
    pub(crate) fn value_is_object_like(&self, value: &DexValue) -> bool {
        crate::dex_run::fw_value_is_object_like(value)
    }

    #[inline]
    pub(crate) fn value_identity_key(&self, value: &DexValue) -> String {
        crate::dex_run::fw_value_identity_key(value)
    }

    #[inline]
    pub(crate) fn value_class_descriptor<'b>(&self, value: &'b DexValue) -> Option<&'b str> {
        crate::dex_run::fw_value_class_descriptor(value)
    }

    #[inline]
    pub(crate) fn text(&self) -> Ref<'a, TextState> {
        self.program.fw_text()
    }

    #[inline]
    pub(crate) fn text_mut(&self) -> RefMut<'a, TextState> {
        self.program.fw_text_mut()
    }

    #[inline]
    pub(crate) fn collections(&self) -> Ref<'a, CollectionState> {
        self.program.fw_collections()
    }

    #[inline]
    pub(crate) fn collections_mut(&self) -> RefMut<'a, CollectionState> {
        self.program.fw_collections_mut()
    }

    #[inline]
    pub(crate) fn graphics(&self) -> Ref<'a, GraphicsState> {
        self.program.fw_graphics()
    }

    #[inline]
    pub(crate) fn graphics_mut(&self) -> RefMut<'a, GraphicsState> {
        self.program.fw_graphics_mut()
    }

    #[inline]
    pub(crate) fn view(&self) -> Ref<'a, ViewState> {
        self.program.fw_view()
    }

    #[inline]
    pub(crate) fn view_mut(&self) -> RefMut<'a, ViewState> {
        self.program.fw_view_mut()
    }

    #[inline]
    pub(crate) fn app(&self) -> Ref<'a, AppState> {
        self.program.fw_app()
    }

    #[inline]
    pub(crate) fn app_mut(&self) -> RefMut<'a, AppState> {
        self.program.fw_app_mut()
    }

    #[inline]
    pub(crate) fn resources(&self) -> Ref<'a, ResourcesState> {
        self.program.fw_resources()
    }

    #[inline]
    pub(crate) fn resources_mut(&self) -> RefMut<'a, ResourcesState> {
        self.program.fw_resources_mut()
    }

    #[inline]
    pub(crate) fn storage(&self) -> Ref<'a, StorageState> {
        self.program.fw_storage()
    }

    #[inline]
    pub(crate) fn storage_mut(&self) -> RefMut<'a, StorageState> {
        self.program.fw_storage_mut()
    }

    #[inline]
    pub(crate) fn io_net(&self) -> Ref<'a, IoNetState> {
        self.program.fw_io_net()
    }

    #[inline]
    pub(crate) fn io_net_mut(&self) -> RefMut<'a, IoNetState> {
        self.program.fw_io_net_mut()
    }

    #[inline]
    pub(crate) fn display_size(&self) -> DisplaySize {
        self.program.fw_display_size()
    }

    #[inline]
    pub(crate) fn program(&self) -> &'a crate::dex_run::DexProgram {
        self.program
    }
}
