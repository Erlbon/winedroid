use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::binary_xml::XmlEvent;
use crate::dex::{DexFieldId, DexMethodId};
use crate::dex_interpreter::{
    DexInvocation, DexObjectRef, DexParkedExecution, DexValue, ObjectClassView,
};
use crate::resource_table::ResourcePrimitive;

use super::helpers::map_identity_key;
use super::{DexAdapterRows, DexHostAction, DexRuntimeViewRoot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeSubList {
    pub(super) parent_key: String,
    pub(super) from_index: usize,
    pub(super) to_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct AdapterItemClick {
    pub(super) list_view: DexValue,
    pub(super) position: i32,
    pub(super) adapter_view_id: i32,
}

pub(super) const ADAPTER_ITEM_CLICK_ID_BASE: i32 = 0x6F00_0000;
const ADAPTER_ITEM_CLICK_ID_MAX: i32 = 0x6FFF_FFFF;

pub(super) struct DexRuntimeState {
    pub(super) next_object_id: u64,
    pub(super) instance_fields: InstanceFieldStore,
    pub(super) reference_fields: ReferenceFieldStore,
    // cite: frameworks-base View.java#measure, requestLayout, mMeasureCache
    pub(super) view_measure_caches: ObjectMap<Vec<(u64, u64)>>,
    pub(super) static_fields: StaticFieldStore,
    pub(super) initialized_classes: HashSet<String>,
    pub(super) initializing_classes: HashMap<String, String>,
    pub(super) class_initialization_waiters: HashMap<String, Vec<ClassInitializationWaiter>>,
    pub(super) map_entries: ObjectMap<crate::fxhash::FxHashMap<String, (DexValue, DexValue)>>,
    pub(super) map_entry_objects: HashMap<String, (DexValue, DexValue)>,
    pub(super) list_entries: ObjectMap<Vec<DexValue>>,
    pub(super) list_sub_lists: ObjectMap<RuntimeSubList>,
    pub(super) tree_set_comparators: HashMap<String, DexValue>,
    pub(super) iterator_entries: HashMap<String, Vec<DexValue>>,
    pub(super) iterator_positions: HashMap<String, usize>,
    pub(super) iterator_sources: HashMap<String, String>,
    pub(super) iterator_last_returned_indices: HashMap<String, usize>,
    pub(super) array_entries: ArrayStore,
    pub(super) json_entries: HashMap<(String, String), DexValue>,
    pub(super) content_values_entries: HashMap<(String, String), DexValue>,
    pub(super) bundle_entries: HashMap<(String, String), DexValue>,
    pub(super) sparse_array_entries: ObjectMap<Vec<(i32, DexValue)>>,
    pub(super) sqlite_database_paths: HashMap<String, PathBuf>,
    pub(super) sqlite_cursors: HashMap<String, SqliteCursorState>,
    // cite: frameworks-base SQLiteProgram.java#bindString, bindLong
    pub(super) sqlite_bind_values: HashMap<(String, usize), DexValue>,
    // cite: frameworks-base SQLiteStatement.java#SQLiteStatement
    // cite: frameworks-base SQLiteProgram.java#mSql
    pub(super) sqlite_statement_sql: HashMap<String, String>,
    pub(super) sqlite_statement_database: HashMap<String, DexValue>,
    // cite: frameworks-base SQLiteOpenHelper.java#getDatabaseLocked, mDatabase
    pub(super) sqlite_open_helpers_opened: HashSet<String>,
    pub(super) shared_preferences_entries: HashMap<(String, String), DexValue>,
    pub(super) shared_preferences_storage_kinds:
        HashMap<String, crate::guest_filesystem::PrivateStorageKind>,
    pub(super) context_storage_kinds: HashMap<String, crate::guest_filesystem::PrivateStorageKind>,
    pub(super) intent_extras: HashMap<(String, String), DexValue>,
    pub(super) adapter_item_click_listeners: HashMap<(String, i32), DexValue>,
    pub(super) shared_preferences_editors: HashMap<String, SharedPreferencesEditorState>,
    pub(super) string_values: ObjectMap<String>,
    pub(super) string_builder_values: ObjectMap<String>,
    pub(super) string_writer_values: HashMap<String, String>,
    pub(super) number_format_values: HashMap<String, NumberFormatState>,
    pub(super) input_stream_values: HashMap<String, InputStreamState>,
    pub(super) sax_attributes: HashMap<String, Vec<(String, String)>>,
    pub(super) spannable_spans: HashMap<String, Vec<SpannableSpanState>>,
    pub(super) enum_values: HashMap<String, EnumRuntimeValue>,
    pub(super) atomic_boolean_values: ObjectMap<i32>,
    pub(super) atomic_integer_values: ObjectMap<i32>,
    pub(super) atomic_reference_values: ObjectMap<DexValue>,
    pub(super) weak_reference_values: ObjectMap<DexValue>,
    pub(super) handler_loopers: HashMap<String, DexValue>,
    pub(super) current_guest_thread: DexValue,
    pub(super) boot_wall_clock_millis: i64,
    pub(super) main_thread_uptime_millis: i64,
    pub(super) next_frame_time_nanos: i64,
    pub(super) frame_time_taken_since_drive: bool,
    pub(super) traversal_dispatched_since_drive: bool,
    pub(super) frame_interval_nanos: i64,
    pub(super) next_main_thread_sequence: u64,
    pub(super) main_thread_tasks: Vec<MainThreadTask>,
    pub(super) handler_posts: Vec<HandlerPost>,
    pub(super) choreographer_frame_callbacks: Vec<DexValue>,
    pub(super) choreographer_delayed_frame_callbacks: Vec<ChoreographerFrameCallback>,
    pub(super) choreographer_runnable_callbacks: Vec<ChoreographerRunnableCallback>,
    pub(super) parked_threads: HashMap<String, DexParkedExecution>,
    pub(super) next_parked_runtime_action_id: u64,
    pub(super) parked_runtime_actions: HashMap<u64, ParkedRuntimeAction>,
    pub(super) thread_park_permits: HashSet<String>,
    pub(super) parked_thread_values: HashMap<String, DexValue>,
    pub(super) parked_thread_deadlines: HashMap<String, i64>,
    pub(super) thread_resumes: Vec<ThreadResume>,
    pub(super) random_seeds: HashMap<String, i64>,
    pub(super) string_reader_values: HashMap<String, StringReaderState>,
    pub(super) regex_patterns: HashMap<String, String>,
    pub(super) regex_matchers: HashMap<String, RegexMatcherState>,
    pub(super) bootstrap_field_owners: HashMap<String, BootstrapFieldOwner>,
    pub(super) unsafe_field_offsets: HashMap<i64, DexFieldId>,
    pub(super) accessibility_state_change_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) accessibility_touch_exploration_state_change_listeners:
        HashMap<String, Vec<DexValue>>,
    pub(super) matrix_values: ObjectMap<AndroidMatrixState>,
    pub(super) big_decimal_values: HashMap<String, String>,
    pub(super) big_integer_values: HashMap<String, String>,
    pub(super) math_context_values: HashMap<String, MathContextRuntimeValue>,
    pub(super) intent_filter_actions: HashMap<String, Vec<String>>,
    pub(super) component_callbacks: HashMap<String, Vec<DexValue>>,
    pub(super) activity_lifecycle_callbacks: HashMap<String, Vec<DexValue>>,
    pub(super) view_tags: HashMap<(String, i32), DexValue>,
    pub(super) annotation_elements: HashMap<(String, String), DexValue>,
    pub(super) back_invoked_callbacks: HashMap<String, Vec<(i32, DexValue)>>,
    pub(super) view_click_listeners: HashMap<String, DexValue>,
    pub(super) view_text_watchers: HashMap<String, Vec<DexValue>>,
    pub(super) view_attach_state_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) view_tree_global_layout_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) view_tree_draw_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) view_tree_pre_draw_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) view_tree_scroll_changed_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) view_tree_window_focus_change_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) view_tree_touch_mode_change_listeners: HashMap<String, Vec<DexValue>>,
    pub(super) bitmap_encoded_images: HashMap<String, Vec<u8>>,
    pub(super) bitmap_canvas_owners: crate::fxhash::FxHashMap<String, String>,
    pub(super) canvas_draw_ops: ObjectMap<Vec<CanvasDrawOp>>,
    pub(super) active_canvas_key: Option<String>,
    pub(super) render_node_draw_ops: ObjectMap<Vec<CanvasDrawOp>>,
    pub(super) render_node_generations: ObjectMap<u64>,
    pub(super) view_render_nodes: HashMap<String, DexValue>,
    pub(super) view_render_node_dirty: HashSet<String>,
    pub(super) view_render_node_generations: HashMap<String, u64>,
    pub(super) root_render_nodes: HashMap<String, DexValue>,
    pub(super) root_render_node_generations: HashMap<String, u64>,
    pub(super) runtime_canvas_frames: Vec<RuntimeCanvasFrame>,
    pub(super) window_visible_frame: Option<(i32, i32)>,
    pub(super) path_ops: ObjectMap<Vec<PathOp>>,
    pub(super) view_declared_on_click_handlers: HashMap<String, String>,
    pub(super) view_group_children: ObjectMap<Vec<DexValue>>,
    pub(super) view_parents: ObjectMap<DexValue>,
    pub(super) adapter_bound_view: HashMap<String, DexValue>,
    pub(super) adapter_rows: HashMap<i32, DexAdapterRows>,
    pub(super) adapter_item_clicks: HashMap<i32, AdapterItemClick>,
    pub(super) next_adapter_item_click_id: i32,
    // cite: frameworks-base View.java#setOnClickListener
    pub(super) dynamic_view_click_targets: HashMap<i32, DexValue>,
    pub(super) focused_view: Option<DexValue>,
    pub(super) options_menu: Vec<RuntimeMenuItem>,
    pub(super) inflated_preferences: Vec<InflatedPreference>,
    pub(super) pending_fragment: Option<DexValue>,
    pub(super) action_bar_title: Option<String>,
    pub(super) action_bar_nav_icon: Option<i32>,
    pub(super) action_bar_nav_click: Option<DexValue>,
    pub(super) action_bar_overflow_open: bool,
    pub(super) action_bar_present: bool,
    pub(super) action_bar_home_as_up: bool,
    pub(super) runtime_view_roots: Vec<DexRuntimeViewRoot>,
    pub(super) traversal_request: TraversalRequest,
    pub(super) inflated_view_children: HashMap<(String, i32), DexValue>,
    pub(super) layout_root_descriptors: HashMap<i32, Option<String>>,
    pub(super) decor_action_bar: Option<bool>,
    pub(super) xml_parsers: HashMap<String, XmlParserState>,
    pub(super) menus: HashMap<String, RuntimeMenu>,
    pub(super) active_menu_overlays: Vec<RuntimeMenuOverlay>,
    pub(super) active_dialog_overlays: Vec<RuntimeDialogOverlay>,
    pub(super) themes: HashMap<String, RuntimeTheme>,
    pub(super) typed_arrays: HashMap<String, RuntimeTypedArray>,
    pub(super) host_actions: Vec<DexHostAction>,
    pub(super) activity_stack: Vec<RuntimeActivity>,
    pub(super) activity_receiver: Option<DexValue>,
    pub(super) application_instance: Option<DexValue>,
    pub(super) content_layouts: Vec<i32>,
    pub(super) inflated_layouts: Vec<i32>,
    pub(super) dialog_content_layouts: Vec<i32>,
    pub(super) view_lookup_ids: Vec<i32>,
}

impl DexRuntimeState {
    pub(super) fn allocate_adapter_item_click_id(&mut self) -> i32 {
        let id = self.next_adapter_item_click_id;
        self.next_adapter_item_click_id = if id >= ADAPTER_ITEM_CLICK_ID_MAX {
            ADAPTER_ITEM_CLICK_ID_BASE
        } else {
            id + 1
        };
        id
    }

    pub(super) fn field(&self, owner_key: &str, field_signature: &str) -> Option<DexValue> {
        match parse_owner(owner_key)? {
            Ok(id) => self.instance_fields.object_field(id, field_signature),
            Err(reference) => self
                .reference_fields
                .reference_field(reference, field_signature)
                .cloned(),
        }
    }

    pub(super) fn value_field(&self, object: &DexValue, field_signature: &str) -> Option<DexValue> {
        match object {
            DexValue::Object(object) => self
                .instance_fields
                .object_field(object.id, field_signature),
            DexValue::Reference(reference) => self
                .reference_fields
                .reference_field(reference, field_signature)
                .cloned(),
            _ => None,
        }
    }

    pub(super) fn value_field_cached(
        &self,
        object: &DexValue,
        field_signature: &str,
        ic: &mut Option<(u32, u16)>,
    ) -> Option<DexValue> {
        match object {
            DexValue::Object(object) => {
                self.instance_fields
                    .object_field_cached(object.id, field_signature, ic)
            }
            DexValue::Reference(reference) => self
                .reference_fields
                .reference_field(reference, field_signature)
                .cloned(),
            _ => None,
        }
    }

    pub(super) fn set_field(&mut self, owner_key: &str, field_signature: &str, value: DexValue) {
        if field_signature == CANVAS_BITMAP_FIELD_SIGNATURE {
            let bitmap_key = map_identity_key(&value);
            self.bitmap_canvas_owners
                .insert(bitmap_key, owner_key.to_owned());
        }
        match parse_owner(owner_key) {
            Some(Ok(id)) => {
                let mut ic = None;
                self.instance_fields
                    .set_object_field_cached(id, field_signature, value, &mut ic);
            }
            Some(Err(reference)) => {
                let reference = reference.to_owned();
                self.reference_fields
                    .set_reference_field(&reference, field_signature, value);
            }
            None => {}
        }
    }

    pub(super) fn remove_field(
        &mut self,
        owner_key: &str,
        field_signature: &str,
    ) -> Option<DexValue> {
        match parse_owner(owner_key)? {
            Ok(id) => self
                .instance_fields
                .remove_object_field(id, field_signature),
            Err(reference) => self
                .reference_fields
                .remove_reference_field(reference, field_signature),
        }
    }

    pub(super) fn insert_field(
        &mut self,
        key: (String, String),
        value: DexValue,
    ) -> Option<DexValue> {
        let previous = self.field(&key.0, &key.1);
        self.set_field(&key.0, &key.1, value);
        previous
    }

    pub(super) fn fields_of(&self, owner_key: &str) -> Option<FieldsView<'_>> {
        match parse_owner(owner_key)? {
            Ok(id) => self.instance_fields.fields_of_object(id),
            Err(reference) => self.reference_fields.fields_of_reference(reference),
        }
    }

    pub(super) fn iter_preference_group_owners(
        &self,
    ) -> impl Iterator<Item = (OwnerRef<'_>, FieldsView<'_>)> {
        self.instance_fields.iter_preference_group_objects().chain(
            self.reference_fields
                .iter_preference_group_references()
                .map(|(reference, fields)| (OwnerRef::Reference(reference), fields)),
        )
    }

    pub(super) fn iter_reference_fields(&self) -> impl Iterator<Item = (&str, FieldsView<'_>)> {
        self.reference_fields.iter_references()
    }

    pub(super) fn new() -> Self {
        Self {
            next_object_id: 1,
            instance_fields: InstanceFieldStore::default(),
            reference_fields: ReferenceFieldStore::default(),
            view_measure_caches: ObjectMap::default(),
            static_fields: StaticFieldStore::default(),
            initialized_classes: HashSet::new(),
            initializing_classes: HashMap::new(),
            class_initialization_waiters: HashMap::new(),
            map_entries: ObjectMap::default(),
            map_entry_objects: HashMap::new(),
            list_entries: ObjectMap::default(),
            list_sub_lists: ObjectMap::default(),
            tree_set_comparators: HashMap::new(),
            iterator_entries: HashMap::new(),
            iterator_positions: HashMap::new(),
            iterator_sources: HashMap::new(),
            iterator_last_returned_indices: HashMap::new(),
            array_entries: ArrayStore::default(),
            json_entries: HashMap::new(),
            content_values_entries: HashMap::new(),
            bundle_entries: HashMap::new(),
            sparse_array_entries: ObjectMap::default(),
            sqlite_database_paths: HashMap::new(),
            sqlite_cursors: HashMap::new(),
            sqlite_bind_values: HashMap::new(),
            sqlite_statement_sql: HashMap::new(),
            sqlite_statement_database: HashMap::new(),
            sqlite_open_helpers_opened: HashSet::new(),
            shared_preferences_entries: HashMap::new(),
            shared_preferences_storage_kinds: HashMap::new(),
            context_storage_kinds: HashMap::new(),
            intent_extras: HashMap::new(),
            adapter_item_click_listeners: HashMap::new(),
            shared_preferences_editors: HashMap::new(),
            string_values: ObjectMap::default(),
            string_builder_values: ObjectMap::default(),
            string_writer_values: HashMap::new(),
            number_format_values: HashMap::new(),
            input_stream_values: HashMap::new(),
            sax_attributes: HashMap::new(),
            spannable_spans: HashMap::new(),
            enum_values: HashMap::new(),
            atomic_boolean_values: ObjectMap::default(),
            atomic_integer_values: ObjectMap::default(),
            atomic_reference_values: ObjectMap::default(),
            weak_reference_values: ObjectMap::default(),
            handler_loopers: HashMap::new(),
            current_guest_thread: DexValue::Reference(std::rc::Rc::from("Ljava/lang/Thread;:main")),
            boot_wall_clock_millis: current_wall_clock_millis(),
            main_thread_uptime_millis: 0,
            next_frame_time_nanos: super::FRAME_INTERVAL_NANOS,
            frame_time_taken_since_drive: true,
            traversal_dispatched_since_drive: false,
            frame_interval_nanos: super::FRAME_INTERVAL_NANOS,
            next_main_thread_sequence: 1,
            main_thread_tasks: Vec::new(),
            handler_posts: Vec::new(),
            choreographer_frame_callbacks: Vec::new(),
            choreographer_delayed_frame_callbacks: Vec::new(),
            choreographer_runnable_callbacks: Vec::new(),
            parked_threads: HashMap::new(),
            next_parked_runtime_action_id: 1,
            parked_runtime_actions: HashMap::new(),
            thread_park_permits: HashSet::new(),
            parked_thread_values: HashMap::new(),
            parked_thread_deadlines: HashMap::new(),
            thread_resumes: Vec::new(),
            random_seeds: HashMap::new(),
            string_reader_values: HashMap::new(),
            regex_patterns: HashMap::new(),
            regex_matchers: HashMap::new(),
            bootstrap_field_owners: HashMap::new(),
            unsafe_field_offsets: HashMap::new(),
            accessibility_state_change_listeners: HashMap::new(),
            accessibility_touch_exploration_state_change_listeners: HashMap::new(),
            matrix_values: ObjectMap::default(),
            big_decimal_values: HashMap::new(),
            big_integer_values: HashMap::new(),
            math_context_values: HashMap::new(),
            intent_filter_actions: HashMap::new(),
            component_callbacks: HashMap::new(),
            activity_lifecycle_callbacks: HashMap::new(),
            view_tags: HashMap::new(),
            annotation_elements: HashMap::new(),
            back_invoked_callbacks: HashMap::new(),
            view_click_listeners: HashMap::new(),
            view_text_watchers: HashMap::new(),
            view_attach_state_listeners: HashMap::new(),
            view_tree_global_layout_listeners: HashMap::new(),
            view_tree_draw_listeners: HashMap::new(),
            view_tree_pre_draw_listeners: HashMap::new(),
            view_tree_scroll_changed_listeners: HashMap::new(),
            view_tree_window_focus_change_listeners: HashMap::new(),
            view_tree_touch_mode_change_listeners: HashMap::new(),
            bitmap_encoded_images: HashMap::new(),
            bitmap_canvas_owners: crate::fxhash::FxHashMap::default(),
            canvas_draw_ops: ObjectMap::default(),
            active_canvas_key: None,
            render_node_draw_ops: ObjectMap::default(),
            render_node_generations: ObjectMap::default(),
            view_render_nodes: HashMap::new(),
            view_render_node_dirty: HashSet::new(),
            view_render_node_generations: HashMap::new(),
            root_render_nodes: HashMap::new(),
            root_render_node_generations: HashMap::new(),
            runtime_canvas_frames: Vec::new(),
            window_visible_frame: None,
            path_ops: ObjectMap::default(),
            view_declared_on_click_handlers: HashMap::new(),
            view_group_children: ObjectMap::default(),
            view_parents: ObjectMap::default(),
            adapter_bound_view: HashMap::new(),
            adapter_rows: HashMap::new(),
            adapter_item_clicks: HashMap::new(),
            next_adapter_item_click_id: ADAPTER_ITEM_CLICK_ID_BASE,
            dynamic_view_click_targets: HashMap::new(),
            focused_view: None,
            options_menu: Vec::new(),
            inflated_preferences: Vec::new(),
            pending_fragment: None,
            action_bar_title: None,
            action_bar_nav_icon: None,
            action_bar_nav_click: None,
            action_bar_overflow_open: false,
            action_bar_present: false,
            action_bar_home_as_up: false,
            runtime_view_roots: Vec::new(),
            traversal_request: TraversalRequest::default(),
            inflated_view_children: HashMap::new(),
            layout_root_descriptors: HashMap::new(),
            decor_action_bar: None,
            xml_parsers: HashMap::new(),
            menus: HashMap::new(),
            active_menu_overlays: Vec::new(),
            active_dialog_overlays: Vec::new(),
            themes: HashMap::new(),
            typed_arrays: HashMap::new(),
            host_actions: Vec::new(),
            activity_stack: Vec::new(),
            activity_receiver: None,
            application_instance: None,
            content_layouts: Vec::new(),
            inflated_layouts: Vec::new(),
            dialog_content_layouts: Vec::new(),
            view_lookup_ids: Vec::new(),
        }
    }

    pub(super) fn take_main_thread_work_with_limit(
        &mut self,
        include_frame_callbacks: bool,
        max_work_items: Option<usize>,
    ) -> MainThreadWork {
        self.resume_expired_parked_threads();
        let mut remaining = max_work_items.unwrap_or(usize::MAX);
        let mut immediate_handler_posts = Vec::new();
        let mut delayed_handler_posts = Vec::new();

        for post in self.handler_posts.drain(..) {
            if post.due_time_millis <= self.main_thread_uptime_millis {
                immediate_handler_posts.push(post);
            } else {
                delayed_handler_posts.push(post);
            }
        }

        self.handler_posts = delayed_handler_posts;
        immediate_handler_posts.sort_by(handler_post_dispatch_order);

        let tasks = take_limited(&mut self.main_thread_tasks, remaining);
        remaining = remaining.saturating_sub(tasks.len());
        let handler_posts = take_limited(&mut immediate_handler_posts, remaining);
        remaining = remaining.saturating_sub(handler_posts.len());
        immediate_handler_posts.extend(std::mem::take(&mut self.handler_posts));
        self.handler_posts = immediate_handler_posts;
        let thread_resumes = take_limited(&mut self.thread_resumes, remaining);
        remaining = remaining.saturating_sub(thread_resumes.len());
        let choreographer_callbacks = if include_frame_callbacks
            && tasks.is_empty()
            && handler_posts.is_empty()
            && thread_resumes.is_empty()
        {
            self.take_due_choreographer_runnable_callbacks(remaining)
        } else {
            Vec::new()
        };
        remaining = remaining.saturating_sub(choreographer_callbacks.len());
        let delayed_frame_callbacks = if include_frame_callbacks
            && tasks.is_empty()
            && handler_posts.is_empty()
            && thread_resumes.is_empty()
        {
            self.take_due_choreographer_frame_callbacks(remaining)
        } else {
            Vec::new()
        };
        remaining = remaining.saturating_sub(delayed_frame_callbacks.len());
        let frame_callbacks = if include_frame_callbacks
            && tasks.is_empty()
            && handler_posts.is_empty()
            && thread_resumes.is_empty()
        {
            let mut callbacks = delayed_frame_callbacks;
            callbacks.extend(take_limited(
                &mut self.choreographer_frame_callbacks,
                remaining,
            ));
            callbacks
        } else {
            Vec::new()
        };

        MainThreadWork {
            tasks,
            handler_posts,
            choreographer_callbacks,
            frame_callbacks,
            thread_resumes,
        }
    }

    fn take_due_choreographer_runnable_callbacks(
        &mut self,
        max_items: usize,
    ) -> Vec<ChoreographerRunnableCallback> {
        if max_items == 0 {
            return Vec::new();
        }

        let mut due = Vec::new();
        let mut pending = Vec::new();
        for callback in self.choreographer_runnable_callbacks.drain(..) {
            if callback.due_time_millis <= self.main_thread_uptime_millis {
                due.push(callback);
            } else {
                pending.push(callback);
            }
        }
        due.sort_by(choreographer_runnable_callback_dispatch_order);
        let mut selected = take_limited(&mut due, max_items);
        due.extend(pending);
        self.choreographer_runnable_callbacks = due;
        selected.shrink_to_fit();
        selected
    }

    fn take_due_choreographer_frame_callbacks(&mut self, max_items: usize) -> Vec<DexValue> {
        if max_items == 0 {
            return Vec::new();
        }

        let mut due = Vec::new();
        let mut pending = Vec::new();
        for callback in self.choreographer_delayed_frame_callbacks.drain(..) {
            if callback.due_time_millis <= self.main_thread_uptime_millis {
                due.push(callback);
            } else {
                pending.push(callback);
            }
        }
        due.sort_by(choreographer_frame_callback_dispatch_order);
        let selected = take_limited(&mut due, max_items)
            .into_iter()
            .map(|callback| callback.callback)
            .collect();
        due.extend(pending);
        self.choreographer_delayed_frame_callbacks = due;
        selected
    }

    pub(super) fn take_frame_time_nanos(&mut self) -> i64 {
        let frame_time_nanos = self.next_frame_time_nanos;
        self.next_frame_time_nanos = self
            .next_frame_time_nanos
            .saturating_add(self.frame_interval_nanos);
        self.frame_time_taken_since_drive = true;
        frame_time_nanos
    }

    pub(super) fn begin_driven_frame(&mut self, skipped_intervals: i64) {
        self.advance_frame_clock_by_skipped_intervals(skipped_intervals);
        self.frame_time_taken_since_drive = false;
        self.traversal_dispatched_since_drive = false;
    }

    // cite: frameworks-base SystemClock.java#uptimeMillis
    pub(super) fn finish_driven_frame(&mut self) {
        if self.frame_time_taken_since_drive {
            return;
        }
        let frame_time_nanos = self.take_frame_time_nanos();
        self.advance_main_thread_uptime_to_frame(frame_time_nanos);
    }

    pub(super) fn has_delayed_handler_posts(&self) -> bool {
        !self.handler_posts.is_empty()
            || !self.parked_thread_deadlines.is_empty()
            || !self.choreographer_delayed_frame_callbacks.is_empty()
            || !self.choreographer_runnable_callbacks.is_empty()
    }

    #[cfg(test)]
    pub(super) fn frame_interval_nanos(&self) -> i64 {
        self.frame_interval_nanos
    }

    pub(super) fn frame_interval_millis_ceil(&self) -> i64 {
        (self.frame_interval_nanos + 999_999) / 1_000_000
    }

    pub(super) fn set_frame_interval_nanos(&mut self, frame_interval_nanos: i64) {
        assert!(
            frame_interval_nanos > 0,
            "frame interval must be positive, got {frame_interval_nanos}"
        );
        if self.next_frame_time_nanos == self.frame_interval_nanos {
            self.next_frame_time_nanos = frame_interval_nanos;
        }
        self.frame_interval_nanos = frame_interval_nanos;
    }

    pub(super) fn advance_frame_clock_by_skipped_intervals(&mut self, skipped_intervals: i64) {
        if skipped_intervals <= 0 {
            return;
        }
        let advance = skipped_intervals.saturating_mul(self.frame_interval_nanos);
        self.next_frame_time_nanos = self.next_frame_time_nanos.saturating_add(advance);
    }

    pub(super) fn current_wall_clock_millis(&self) -> i64 {
        self.boot_wall_clock_millis
            .saturating_add(self.main_thread_uptime_millis)
    }

    pub(super) fn current_monotonic_time_nanos(&self) -> i64 {
        let uptime_nanos = self.main_thread_uptime_millis.saturating_mul(1_000_000);
        let last_frame_time_nanos = self
            .next_frame_time_nanos
            .saturating_sub(self.frame_interval_nanos);

        uptime_nanos.max(last_frame_time_nanos)
    }

    pub(super) fn advance_main_thread_uptime_to_frame(&mut self, frame_time_nanos: i64) {
        let frame_time_millis = frame_time_nanos.div_euclid(1_000_000);
        if frame_time_millis > self.main_thread_uptime_millis {
            self.main_thread_uptime_millis = frame_time_millis;
        }
    }

    pub(super) fn advance_main_thread_uptime_to_next_timed_event(
        &mut self,
        max_wait_millis: i64,
    ) -> bool {
        let next_post_due_millis = self
            .handler_posts
            .iter()
            .map(|post| post.due_time_millis)
            .min();
        let next_park_deadline_millis = self.parked_thread_deadlines.values().copied().min();
        let next_choreographer_frame_millis = self
            .choreographer_delayed_frame_callbacks
            .iter()
            .map(|callback| callback.due_time_millis)
            .min();
        let next_choreographer_runnable_millis = self
            .choreographer_runnable_callbacks
            .iter()
            .map(|callback| callback.due_time_millis)
            .min();
        let next_due_time_millis = [
            next_post_due_millis,
            next_park_deadline_millis,
            next_choreographer_frame_millis,
            next_choreographer_runnable_millis,
        ]
        .into_iter()
        .flatten()
        .min();
        let Some(next_due_time_millis) = next_due_time_millis else {
            return false;
        };

        if next_due_time_millis <= self.main_thread_uptime_millis {
            return false;
        }

        if next_due_time_millis - self.main_thread_uptime_millis > max_wait_millis {
            return false;
        }

        self.main_thread_uptime_millis = next_due_time_millis;
        true
    }

    pub(super) fn main_thread_is_idle(&self) -> bool {
        !self.has_pending_main_work()
    }

    pub(super) fn register_parked_runtime_action(&mut self, action: ParkedRuntimeAction) -> u64 {
        let action_id = self.next_parked_runtime_action_id;
        self.next_parked_runtime_action_id = self.next_parked_runtime_action_id.wrapping_add(1);
        self.parked_runtime_actions.insert(action_id, action);
        action_id
    }

    pub(super) fn take_parked_runtime_action(
        &mut self,
        action_id: u64,
    ) -> Option<ParkedRuntimeAction> {
        self.parked_runtime_actions.remove(&action_id)
    }

    pub(super) fn complete_class_initialization(&mut self, class_descriptor: &str) {
        self.initializing_classes.remove(class_descriptor);
        self.initialized_classes.insert(class_descriptor.to_owned());
        self.resume_class_initialization_waiters(class_descriptor);
    }

    pub(super) fn abort_class_initialization(&mut self, class_descriptor: &str) {
        self.initializing_classes.remove(class_descriptor);
        self.resume_class_initialization_waiters(class_descriptor);
    }

    fn resume_class_initialization_waiters(&mut self, class_descriptor: &str) {
        let Some(waiters) = self.class_initialization_waiters.remove(class_descriptor) else {
            return;
        };
        self.thread_resumes
            .extend(waiters.into_iter().map(|waiter| ThreadResume {
                thread: waiter.thread,
                execution: waiter.execution,
            }));
    }

    pub(super) fn discard_parked_runtime_actions(&mut self, execution: &DexParkedExecution) {
        for action_id in execution.runtime_action_ids() {
            let Some(action) = self.parked_runtime_actions.remove(&action_id) else {
                continue;
            };
            match action {
                ParkedRuntimeAction::ContinueClassInitialization(continuation) => {
                    self.abort_class_initialization(&continuation.class_descriptor);
                }
                ParkedRuntimeAction::FinishClassInitialization(class_descriptor) => {
                    self.abort_class_initialization(&class_descriptor);
                }
                ParkedRuntimeAction::InvokeExactVoid { .. }
                | ParkedRuntimeAction::InvokeBuiltinVoid { .. } => {}
            }
        }
    }

    // cite: libcore LockSupport.java#park, unpark
    pub(super) fn store_parked_thread(
        &mut self,
        thread: &DexValue,
        execution: DexParkedExecution,
    ) -> Option<()> {
        if let Some(class_descriptor) = execution.waiting_class_descriptor().map(str::to_owned) {
            self.class_initialization_waiters
                .entry(class_descriptor)
                .or_default()
                .push(ClassInitializationWaiter {
                    thread: thread.clone(),
                    execution,
                });
            return Some(());
        }
        let key = thread_storage_key(thread)?;
        if self.thread_park_permits.remove(&key) {
            self.thread_resumes.push(ThreadResume {
                thread: thread.clone(),
                execution,
            });
            return Some(());
        }
        // cite: libcore LockSupport.java#parkNanos
        if let Some(nanos) = execution.park_timeout_nanos() {
            let deadline = self
                .main_thread_uptime_millis
                .saturating_add(nanos.max(0) / 1_000_000);
            self.parked_thread_deadlines.insert(key.clone(), deadline);
        }
        self.parked_thread_values
            .insert(key.clone(), thread.clone());
        self.parked_threads.insert(key, execution);
        Some(())
    }

    pub(super) fn resume_expired_parked_threads(&mut self) {
        let expired: Vec<String> = self
            .parked_thread_deadlines
            .iter()
            .filter(|(_, deadline)| **deadline <= self.main_thread_uptime_millis)
            .map(|(key, _)| key.clone())
            .collect();
        for key in expired {
            self.parked_thread_deadlines.remove(&key);
            let Some(execution) = self.parked_threads.remove(&key) else {
                continue;
            };
            let Some(thread) = self.parked_thread_values.remove(&key) else {
                continue;
            };
            self.thread_resumes.push(ThreadResume { thread, execution });
        }
    }

    // cite: libcore LockSupport.java#unpark
    pub(super) fn unpark_thread(&mut self, thread: &DexValue) -> Option<bool> {
        let key = thread_storage_key(thread)?;
        let Some(execution) = self.parked_threads.remove(&key) else {
            self.thread_park_permits.insert(key);
            return Some(false);
        };
        self.parked_thread_deadlines.remove(&key);
        self.parked_thread_values.remove(&key);

        self.thread_resumes.push(ThreadResume {
            thread: thread.clone(),
            execution,
        });
        Some(true)
    }

    pub(super) fn post_main_thread_task(&mut self, task: MainThreadTask) {
        self.main_thread_tasks.push(task);
    }

    pub(super) fn post_handler_runnable(
        &mut self,
        handler_key: String,
        runnable: DexValue,
        delay_millis: i64,
        at_front: bool,
    ) {
        let sequence = self.next_main_thread_sequence;
        self.next_main_thread_sequence += 1;
        let due_time_millis = self.main_thread_uptime_millis + delay_millis.max(0);
        let post = HandlerPost {
            handler_key,
            runnable,
            delay_millis,
            due_time_millis,
            sequence,
            at_front,
        };
        if at_front {
            self.handler_posts.insert(0, post);
        } else {
            self.handler_posts.push(post);
        }
    }

    pub(super) fn post_choreographer_frame_callback(
        &mut self,
        callback: DexValue,
        delay_millis: i64,
    ) {
        if delay_millis <= 0 {
            self.choreographer_frame_callbacks.push(callback);
            return;
        }

        let sequence = self.next_main_thread_sequence;
        self.next_main_thread_sequence += 1;
        self.choreographer_delayed_frame_callbacks
            .push(ChoreographerFrameCallback {
                callback,
                due_time_millis: self.main_thread_uptime_millis + delay_millis,
                sequence,
            });
    }

    pub(super) fn remove_choreographer_frame_callback(&mut self, callback: &DexValue) {
        let callback_key = map_identity_key(callback);
        self.choreographer_frame_callbacks
            .retain(|registered| map_identity_key(registered) != callback_key);
        self.choreographer_delayed_frame_callbacks
            .retain(|registered| map_identity_key(&registered.callback) != callback_key);
    }

    pub(super) fn post_choreographer_runnable_callback(
        &mut self,
        callback_type: i32,
        action: DexValue,
        token: DexValue,
        delay_millis: i64,
    ) {
        let sequence = self.next_main_thread_sequence;
        self.next_main_thread_sequence += 1;
        self.choreographer_runnable_callbacks
            .push(ChoreographerRunnableCallback {
                callback_type,
                action,
                token,
                due_time_millis: self.main_thread_uptime_millis + delay_millis.max(0),
                sequence,
            });
    }

    pub(super) fn remove_choreographer_runnable_callbacks(
        &mut self,
        callback_type: i32,
        action: &DexValue,
        token: &DexValue,
    ) {
        let action_key = runtime_value_is_object_like(action).then(|| map_identity_key(action));
        let token_key = runtime_value_is_object_like(token).then(|| map_identity_key(token));
        self.choreographer_runnable_callbacks.retain(|callback| {
            if callback.callback_type != callback_type {
                return true;
            }
            let action_matches = match action_key.as_ref() {
                Some(key) => map_identity_key(&callback.action) == *key,
                None => true,
            };
            let token_matches = match token_key.as_ref() {
                Some(key) => map_identity_key(&callback.token) == *key,
                None => true,
            };
            !(action_matches && token_matches)
        });
    }

    pub(super) fn request_layout_traversal(&mut self) {
        self.traversal_request.layout_requested = true;
        self.traversal_request.draw_requested = true;
    }

    pub(super) fn request_draw_traversal(&mut self) {
        self.traversal_request.draw_requested = true;
    }

    pub(super) fn has_traversal_request(&self) -> bool {
        self.traversal_request.layout_requested || self.traversal_request.draw_requested
    }

    pub(super) fn has_dispatchable_traversal_request(&self) -> bool {
        self.has_traversal_request() && !self.traversal_dispatched_since_drive
    }

    // cite: frameworks-base ViewRootImpl.java#scheduleTraversals
    // cite: androidx AndroidUiDispatcher.android.kt#postFrameCallback
    pub(super) fn next_wake_delay_millis(&self) -> Option<i64> {
        if self.has_traversal_request()
            || !self.main_thread_tasks.is_empty()
            || !self.thread_resumes.is_empty()
            || !self.choreographer_frame_callbacks.is_empty()
            || self.has_due_choreographer_frame_work()
        {
            return Some(0);
        }

        let frame_interval = self.frame_interval_millis_ceil();
        let now = self.main_thread_uptime_millis;
        let mut earliest: Option<i64> = None;
        for post in &self.handler_posts {
            let delay = post.due_time_millis.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }
        for deadline in self.parked_thread_deadlines.values() {
            let delay = deadline.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }
        for callback in &self.choreographer_delayed_frame_callbacks {
            let delay = callback.due_time_millis.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }
        for callback in &self.choreographer_runnable_callbacks {
            let delay = callback.due_time_millis.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }

        match earliest {
            Some(delay) if delay <= frame_interval => Some(0),
            Some(delay) => Some(delay),
            None => None,
        }
    }

    fn has_due_choreographer_frame_work(&self) -> bool {
        self.choreographer_delayed_frame_callbacks
            .iter()
            .any(|callback| callback.due_time_millis <= self.main_thread_uptime_millis)
            || self
                .choreographer_runnable_callbacks
                .iter()
                .any(|callback| callback.due_time_millis <= self.main_thread_uptime_millis)
    }

    pub(super) fn has_pending_non_frame_main_work(&self) -> bool {
        let horizon = self
            .main_thread_uptime_millis
            .saturating_add(self.frame_interval_millis_ceil());
        self.has_traversal_request()
            || !self.main_thread_tasks.is_empty()
            || !self.thread_resumes.is_empty()
            || self
                .handler_posts
                .iter()
                .any(|post| post.due_time_millis <= horizon)
            || self
                .parked_thread_deadlines
                .values()
                .any(|deadline| *deadline <= horizon)
    }

    pub(super) fn has_pending_main_work(&self) -> bool {
        self.has_pending_non_frame_main_work()
            || !self.choreographer_frame_callbacks.is_empty()
            || self.has_due_choreographer_frame_work()
    }

    pub(super) fn take_traversal_request(&mut self) -> Option<TraversalRequest> {
        if self.traversal_dispatched_since_drive {
            return None;
        }

        let request = std::mem::take(&mut self.traversal_request);
        if !request.layout_requested && !request.draw_requested {
            return None;
        }

        self.traversal_dispatched_since_drive = true;
        Some(request)
    }
}

fn take_limited<T>(items: &mut Vec<T>, max_items: usize) -> Vec<T> {
    if max_items == 0 {
        return Vec::new();
    }
    if items.len() <= max_items {
        return std::mem::take(items);
    }

    let remaining = items.split_off(max_items);
    std::mem::replace(items, remaining)
}

fn current_wall_clock_millis() -> i64 {
    let Ok(duration) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return 0;
    };

    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct RuntimeTheme {
    pub(super) styles: Vec<RuntimeThemeStyle>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeThemeStyle {
    pub(super) resource_id: u32,
    pub(super) force: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct RuntimeTypedArray {
    pub(super) values: HashMap<i32, ResourcePrimitive>,
}

// cite: art array.h#Array, PrimitiveArray
// cite: art object_array.h#ObjectArray
pub(crate) const ARRAY_KIND_NONE: u8 = 0;
pub(crate) const ARRAY_KIND_INT: u8 = 1;
pub(crate) const ARRAY_KIND_LONG: u8 = 2;
pub(crate) const ARRAY_KIND_OBJECT: u8 = 3;

pub(super) const FIELD_TAG_UNSET: u8 = 0;
pub(super) const FIELD_TAG_NULL: u8 = 1;
pub(super) const FIELD_TAG_INT: u8 = 2;
pub(super) const FIELD_TAG_LONG: u8 = 3;
pub(super) const FIELD_TAG_FLOAT: u8 = 4;
pub(super) const FIELD_TAG_STRING: u8 = 5;
pub(super) const FIELD_TAG_REFERENCE: u8 = 6;
pub(super) const FIELD_TAG_OBJECT: u8 = 7;
pub(super) const FIELD_TAG_BOXED_OBJECT: u8 = 8;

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

pub(crate) const INVOKE_CACHE_EMPTY: u32 = u32::MAX - 1;
pub(crate) const INVOKE_CACHE_DIRECT: u32 = u32::MAX;
pub(crate) const INVOKE_CACHE_FAST_BUILTIN: u32 = u32::MAX - 2;
pub(crate) const INVOKE_CACHE_NULL_ASSERT: u32 = u32::MAX - 3;
pub(crate) const INVOKE_CACHE_NOOP_VOID: u32 = u32::MAX - 4;
pub(crate) const DIRECT_INVOKE_MAX_ARGS: usize = 6;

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

#[derive(Debug, Clone)]
pub(super) enum RuntimeArray {
    Int(Vec<i32>),
    Long(Vec<i64>),
    Object {
        tags: Vec<u8>,
        words: Vec<u64>,
        boxed: Vec<Option<Rc<str>>>,
        object_classes: *const ObjectClassView,
    },
}

impl PartialEq for RuntimeArray {
    fn eq(&self, other: &Self) -> bool {
        self.equals(other)
    }
}

#[inline]
fn decode_array_slot(
    tags: &[u8],
    words: &[u64],
    boxed: &[Option<Rc<str>>],
    object_classes: *const ObjectClassView,
    index: usize,
) -> Option<DexValue> {
    let tag = *tags.get(index)?;
    let word = *words.get(index)?;
    match tag {
        FIELD_TAG_UNSET => Some(DexValue::Uninitialized),
        FIELD_TAG_NULL => Some(DexValue::Null),
        FIELD_TAG_INT => Some(DexValue::Int(word as u32 as i32)),
        FIELD_TAG_LONG => Some(DexValue::Long(word as i64)),
        FIELD_TAG_FLOAT => Some(DexValue::Float(f32::from_bits(word as u32))),
        FIELD_TAG_STRING => Some(DexValue::String(boxed.get(index)?.as_ref()?.clone())),
        FIELD_TAG_REFERENCE => Some(DexValue::Reference(boxed.get(index)?.as_ref()?.clone())),
        FIELD_TAG_OBJECT => {
            let class_descriptor =
                crate::dex_interpreter::lookup_object_class_from_view(object_classes, word)?;
            Some(DexValue::Object(DexObjectRef {
                id: word,
                class_descriptor,
            }))
        }
        FIELD_TAG_BOXED_OBJECT => Some(DexValue::Object(DexObjectRef {
            id: word,
            class_descriptor: boxed.get(index)?.as_ref()?.clone(),
        })),
        _ => None,
    }
}

#[inline]
fn encode_array_slot(
    tags: &mut [u8],
    words: &mut [u64],
    boxed: &mut Vec<Option<Rc<str>>>,
    object_classes: *const ObjectClassView,
    index: usize,
    value: DexValue,
) {
    match value {
        DexValue::Uninitialized => {
            tags[index] = FIELD_TAG_UNSET;
            words[index] = 0;
            if let Some(entry) = boxed.get_mut(index) {
                *entry = None;
            }
        }
        DexValue::Null => {
            tags[index] = FIELD_TAG_NULL;
            words[index] = 0;
            if let Some(entry) = boxed.get_mut(index) {
                *entry = None;
            }
        }
        DexValue::Int(v) => {
            tags[index] = FIELD_TAG_INT;
            words[index] = u64::from(v as u32);
            if let Some(entry) = boxed.get_mut(index) {
                *entry = None;
            }
        }
        DexValue::Long(v) => {
            tags[index] = FIELD_TAG_LONG;
            words[index] = v as u64;
            if let Some(entry) = boxed.get_mut(index) {
                *entry = None;
            }
        }
        DexValue::Float(v) => {
            tags[index] = FIELD_TAG_FLOAT;
            words[index] = u64::from(v.to_bits());
            if let Some(entry) = boxed.get_mut(index) {
                *entry = None;
            }
        }
        DexValue::String(s) => {
            if boxed.len() <= index {
                boxed.resize_with(index + 1, || None);
            }
            tags[index] = FIELD_TAG_STRING;
            words[index] = 0;
            boxed[index] = Some(s);
        }
        DexValue::Reference(r) => {
            if boxed.len() <= index {
                boxed.resize_with(index + 1, || None);
            }
            tags[index] = FIELD_TAG_REFERENCE;
            words[index] = 0;
            boxed[index] = Some(r);
        }
        DexValue::Object(obj) => {
            if crate::dex_interpreter::is_registered_object_class_in_view(
                object_classes,
                obj.id,
                &obj.class_descriptor,
            ) {
                tags[index] = FIELD_TAG_OBJECT;
                words[index] = obj.id;
                if let Some(entry) = boxed.get_mut(index) {
                    *entry = None;
                }
            } else {
                if boxed.len() <= index {
                    boxed.resize_with(index + 1, || None);
                }
                tags[index] = FIELD_TAG_BOXED_OBJECT;
                words[index] = obj.id;
                boxed[index] = Some(obj.class_descriptor);
            }
        }
    }
}

impl RuntimeArray {
    fn object_from_values(values: Vec<DexValue>, object_classes: *const ObjectClassView) -> Self {
        let len = values.len();
        let mut tags = vec![FIELD_TAG_NULL; len];
        let mut words = vec![0u64; len];
        let mut boxed = Vec::new();
        for (index, value) in values.into_iter().enumerate() {
            encode_array_slot(
                &mut tags,
                &mut words,
                &mut boxed,
                object_classes,
                index,
                value,
            );
        }
        Self::Object {
            tags,
            words,
            boxed,
            object_classes,
        }
    }

    pub(super) fn from_descriptor_and_size(descriptor: &str, size: usize) -> Self {
        match descriptor {
            "[Z" | "[B" | "[C" | "[S" | "[I" => Self::Int(vec![0; size]),
            "[J" => Self::Long(vec![0; size]),
            _ => match super::bootstrap_fields::default_array_value(descriptor) {
                DexValue::Null => Self::Object {
                    tags: vec![FIELD_TAG_NULL; size],
                    words: vec![0; size],
                    boxed: Vec::new(),
                    object_classes: std::ptr::null(),
                },
                DexValue::Float(v) => Self::Object {
                    tags: vec![FIELD_TAG_FLOAT; size],
                    words: vec![u64::from(v.to_bits()); size],
                    boxed: Vec::new(),
                    object_classes: std::ptr::null(),
                },
                DexValue::Long(v) => Self::Object {
                    tags: vec![FIELD_TAG_LONG; size],
                    words: vec![v as u64; size],
                    boxed: Vec::new(),
                    object_classes: std::ptr::null(),
                },
                DexValue::Int(v) => Self::Object {
                    tags: vec![FIELD_TAG_INT; size],
                    words: vec![u64::from(v as u32); size],
                    boxed: Vec::new(),
                    object_classes: std::ptr::null(),
                },
                other => Self::object_from_values(vec![other; size], std::ptr::null()),
            },
        }
    }

    pub(super) fn from_descriptor_and_values(descriptor: &str, values: Vec<DexValue>) -> Self {
        match descriptor {
            "[Z" | "[B" | "[C" | "[S" | "[I" => {
                if values.iter().all(|v| matches!(v, DexValue::Int(_))) {
                    let ints = values
                        .into_iter()
                        .map(|v| match v {
                            DexValue::Int(i) => i,
                            _ => unreachable!(),
                        })
                        .collect();
                    Self::Int(ints)
                } else {
                    Self::object_from_values(values, std::ptr::null())
                }
            }
            "[J" => {
                if values.iter().all(|v| matches!(v, DexValue::Long(_))) {
                    let longs = values
                        .into_iter()
                        .map(|v| match v {
                            DexValue::Long(l) => l,
                            _ => unreachable!(),
                        })
                        .collect();
                    Self::Long(longs)
                } else {
                    Self::object_from_values(values, std::ptr::null())
                }
            }
            _ => Self::object_from_values(values, std::ptr::null()),
        }
    }

    pub(super) fn attach_object_classes(&mut self, view: *const ObjectClassView) {
        let Self::Object {
            tags,
            words,
            boxed,
            object_classes,
        } = self
        else {
            return;
        };
        *object_classes = view;
        if view.is_null() || boxed.is_empty() {
            return;
        }
        for index in 0..tags.len() {
            if tags[index] == FIELD_TAG_BOXED_OBJECT {
                if let Some(Some(desc)) = boxed.get(index) {
                    if crate::dex_interpreter::is_registered_object_class_in_view(
                        view,
                        words[index],
                        desc,
                    ) {
                        tags[index] = FIELD_TAG_OBJECT;
                        boxed[index] = None;
                    }
                }
            }
        }
    }

    #[inline]
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Int(v) => v.len(),
            Self::Long(v) => v.len(),
            Self::Object { tags, .. } => tags.len(),
        }
    }

    #[inline]
    pub(super) fn get_value(&self, index: usize) -> Option<DexValue> {
        match self {
            Self::Int(v) => v.get(index).copied().map(DexValue::Int),
            Self::Long(v) => v.get(index).copied().map(DexValue::Long),
            Self::Object {
                tags,
                words,
                boxed,
                object_classes,
            } => decode_array_slot(tags, words, boxed, *object_classes, index),
        }
    }

    #[inline]
    pub(super) fn get_tag_word(&self, index: usize) -> Option<(u8, u64)> {
        match self {
            Self::Object { tags, words, .. } => Some((*tags.get(index)?, *words.get(index)?)),
            _ => None,
        }
    }

    #[inline]
    pub(super) fn get_int(&self, index: usize) -> Option<i32> {
        match self {
            Self::Int(v) => v.get(index).copied(),
            Self::Object { tags, words, .. } => {
                if *tags.get(index)? == FIELD_TAG_INT {
                    Some(*words.get(index)? as u32 as i32)
                } else {
                    None
                }
            }
            Self::Long(_) => None,
        }
    }

    #[inline]
    pub(super) fn get_long(&self, index: usize) -> Option<i64> {
        match self {
            Self::Long(v) => v.get(index).copied(),
            Self::Object { tags, words, .. } => {
                if *tags.get(index)? == FIELD_TAG_LONG {
                    Some(*words.get(index)? as i64)
                } else {
                    None
                }
            }
            Self::Int(_) => None,
        }
    }

    #[inline]
    pub(super) fn set_int(&mut self, index: usize, value: i32) -> bool {
        match self {
            Self::Int(v) => match v.get_mut(index) {
                Some(slot) => {
                    *slot = value;
                    true
                }
                None => false,
            },
            Self::Object {
                tags, words, boxed, ..
            } => {
                if index >= tags.len() {
                    return false;
                }
                tags[index] = FIELD_TAG_INT;
                words[index] = u64::from(value as u32);
                if let Some(entry) = boxed.get_mut(index) {
                    *entry = None;
                }
                true
            }
            Self::Long(_) => false,
        }
    }

    #[inline]
    pub(super) fn set_long(&mut self, index: usize, value: i64) -> bool {
        match self {
            Self::Long(v) => match v.get_mut(index) {
                Some(slot) => {
                    *slot = value;
                    true
                }
                None => false,
            },
            Self::Object {
                tags, words, boxed, ..
            } => {
                if index >= tags.len() {
                    return false;
                }
                tags[index] = FIELD_TAG_LONG;
                words[index] = value as u64;
                if let Some(entry) = boxed.get_mut(index) {
                    *entry = None;
                }
                true
            }
            Self::Int(_) => false,
        }
    }

    #[inline]
    pub(super) fn set_object_id(&mut self, index: usize, object_id: u64) -> bool {
        match self {
            Self::Object {
                tags, words, boxed, ..
            } => {
                if index >= tags.len() {
                    return false;
                }
                tags[index] = FIELD_TAG_OBJECT;
                words[index] = object_id;
                if let Some(entry) = boxed.get_mut(index) {
                    *entry = None;
                }
                true
            }
            _ => false,
        }
    }

    #[inline]
    pub(super) fn set_null(&mut self, index: usize) -> bool {
        match self {
            Self::Object {
                tags, words, boxed, ..
            } => {
                if index >= tags.len() {
                    return false;
                }
                tags[index] = FIELD_TAG_NULL;
                words[index] = 0;
                if let Some(entry) = boxed.get_mut(index) {
                    *entry = None;
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn set_value(&mut self, index: usize, value: DexValue) -> Option<bool> {
        if index >= self.len() {
            return None;
        }
        match (self, value) {
            (Self::Int(v), DexValue::Int(i)) => {
                v[index] = i;
                Some(false)
            }
            (Self::Long(v), DexValue::Long(l)) => {
                v[index] = l;
                Some(false)
            }
            (
                Self::Object {
                    tags,
                    words,
                    boxed,
                    object_classes,
                },
                value,
            ) => {
                encode_array_slot(tags, words, boxed, *object_classes, index, value);
                Some(false)
            }
            (array, value) => {
                let mut boxed = array.to_dex_values();
                boxed[index] = value;
                *array = Self::object_from_values(boxed, std::ptr::null());
                Some(true)
            }
        }
    }

    pub(super) fn copy_within(&mut self, src: std::ops::Range<usize>, dst: usize) {
        let count = src.end.saturating_sub(src.start);
        if count == 0 || src.start == dst {
            return;
        }
        match self {
            Self::Int(v) => v.copy_within(src, dst),
            Self::Long(v) => v.copy_within(src, dst),
            Self::Object {
                tags, words, boxed, ..
            } => {
                tags.copy_within(src.clone(), dst);
                words.copy_within(src.clone(), dst);
                if !boxed.is_empty() {
                    if dst < src.start {
                        for off in 0..count {
                            let val = boxed.get(src.start + off).and_then(Clone::clone);
                            if val.is_some() && boxed.len() <= dst + off {
                                boxed.resize_with(dst + off + 1, || None);
                            }
                            if let Some(slot) = boxed.get_mut(dst + off) {
                                *slot = val;
                            }
                        }
                    } else {
                        for off in (0..count).rev() {
                            let val = boxed.get(src.start + off).and_then(Clone::clone);
                            if val.is_some() && boxed.len() <= dst + off {
                                boxed.resize_with(dst + off + 1, || None);
                            }
                            if let Some(slot) = boxed.get_mut(dst + off) {
                                *slot = val;
                            }
                        }
                    }
                }
            }
        }
    }

    pub(super) fn fill_int_range(&mut self, range: std::ops::Range<usize>, value: i32) {
        match self {
            Self::Int(v) => v[range].fill(value),
            Self::Object {
                tags, words, boxed, ..
            } => {
                tags[range.clone()].fill(FIELD_TAG_INT);
                words[range.clone()].fill(u64::from(value as u32));
                if !boxed.is_empty() {
                    let end = range.end.min(boxed.len());
                    if range.start < end {
                        for entry in &mut boxed[range.start..end] {
                            *entry = None;
                        }
                    }
                }
            }
            Self::Long(_) => {}
        }
    }

    pub(super) fn fill_long_range(&mut self, range: std::ops::Range<usize>, value: i64) {
        match self {
            Self::Long(v) => v[range].fill(value),
            Self::Object {
                tags, words, boxed, ..
            } => {
                tags[range.clone()].fill(FIELD_TAG_LONG);
                words[range.clone()].fill(value as u64);
                if !boxed.is_empty() {
                    let end = range.end.min(boxed.len());
                    if range.start < end {
                        for entry in &mut boxed[range.start..end] {
                            *entry = None;
                        }
                    }
                }
            }
            Self::Int(_) => {}
        }
    }

    pub(super) fn fill_object_range(
        &mut self,
        range: std::ops::Range<usize>,
        value: DexValue,
    ) -> bool {
        match self {
            Self::Object {
                tags,
                words,
                boxed,
                object_classes,
            } => {
                if matches!(value, DexValue::Null) {
                    tags[range.clone()].fill(FIELD_TAG_NULL);
                    words[range.clone()].fill(0);
                    if !boxed.is_empty() {
                        let end = range.end.min(boxed.len());
                        if range.start < end {
                            for entry in &mut boxed[range.start..end] {
                                *entry = None;
                            }
                        }
                    }
                } else {
                    for index in range {
                        encode_array_slot(
                            tags,
                            words,
                            boxed,
                            *object_classes,
                            index,
                            value.clone(),
                        );
                    }
                }
                true
            }
            Self::Int(_) | Self::Long(_) => false,
        }
    }

    pub(super) fn sort_int_range(&mut self, range: std::ops::Range<usize>) -> bool {
        match self {
            Self::Int(v) => {
                v[range].sort_unstable();
                true
            }
            Self::Object { tags, words, .. } => {
                if !tags[range.clone()].iter().all(|&tag| tag == FIELD_TAG_INT) {
                    return false;
                }
                let mut ints: Vec<i32> = words[range.clone()]
                    .iter()
                    .map(|&word| word as u32 as i32)
                    .collect();
                ints.sort_unstable();
                for (slot, value) in words[range].iter_mut().zip(ints) {
                    *slot = u64::from(value as u32);
                }
                true
            }
            Self::Long(_) => false,
        }
    }

    pub(super) fn to_dex_values(&self) -> Vec<DexValue> {
        match self {
            Self::Int(v) => v.iter().copied().map(DexValue::Int).collect(),
            Self::Long(v) => v.iter().copied().map(DexValue::Long).collect(),
            Self::Object {
                tags,
                words,
                boxed,
                object_classes,
            } => (0..tags.len())
                .map(|i| {
                    decode_array_slot(tags, words, boxed, *object_classes, i)
                        .unwrap_or(DexValue::Uninitialized)
                })
                .collect(),
        }
    }

    pub(super) fn slice_to_dex_values(
        &self,
        range: std::ops::Range<usize>,
    ) -> Option<Vec<DexValue>> {
        if range.end > self.len() || range.start > range.end {
            return None;
        }
        Some(match self {
            Self::Int(v) => v[range].iter().copied().map(DexValue::Int).collect(),
            Self::Long(v) => v[range].iter().copied().map(DexValue::Long).collect(),
            Self::Object {
                tags,
                words,
                boxed,
                object_classes,
            } => range
                .map(|i| {
                    decode_array_slot(tags, words, boxed, *object_classes, i)
                        .unwrap_or(DexValue::Uninitialized)
                })
                .collect(),
        })
    }

    pub(super) fn equals(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Long(a), Self::Long(b)) => a == b,
            _ => (0..self.len()).all(|i| self.get_value(i) == other.get_value(i)),
        }
    }

    pub(super) fn header(&mut self) -> JitArrayHeader {
        match self {
            Self::Int(v) => JitArrayHeader {
                data: v.as_mut_ptr() as *mut u8,
                tags: std::ptr::null_mut(),
                len: u32::try_from(v.len()).unwrap_or(u32::MAX),
                kind: ARRAY_KIND_INT,
            },
            Self::Long(v) => JitArrayHeader {
                data: v.as_mut_ptr() as *mut u8,
                tags: std::ptr::null_mut(),
                len: u32::try_from(v.len()).unwrap_or(u32::MAX),
                kind: ARRAY_KIND_LONG,
            },
            Self::Object { tags, words, .. } => JitArrayHeader {
                data: words.as_mut_ptr() as *mut u8,
                tags: tags.as_mut_ptr(),
                len: u32::try_from(tags.len()).unwrap_or(u32::MAX),
                kind: ARRAY_KIND_OBJECT,
            },
        }
    }
}

#[derive(Debug)]
pub(super) struct ArrayStore {
    objects: Vec<Option<RuntimeArray>>,
    headers: Vec<JitArrayHeader>,
    references: crate::fxhash::FxHashMap<String, RuntimeArray>,
    object_class_view: *const ObjectClassView,
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    jit_heap_view: *mut JitHeapView,
}

impl Default for ArrayStore {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            headers: Vec::new(),
            references: crate::fxhash::FxHashMap::default(),
            object_class_view: std::ptr::null(),
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            jit_heap_view: std::ptr::null_mut(),
        }
    }
}

impl ArrayStore {
    pub(super) fn attach_object_class_view(&mut self, view: *const ObjectClassView) {
        self.object_class_view = view;
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    pub(super) fn attach_jit_heap_view(&mut self, view: *mut JitHeapView) {
        self.jit_heap_view = view;
        self.sync_jit_heap_view();
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[inline]
    fn sync_jit_heap_view(&self) {
        if !self.jit_heap_view.is_null() {
            unsafe {
                (*self.jit_heap_view).arrays_ptr = self.headers.as_ptr();
                (*self.jit_heap_view).arrays_len = self.headers.len();
            }
        }
    }

    pub(super) fn insert_object(&mut self, id: u64, mut array: RuntimeArray) {
        let Ok(index) = usize::try_from(id) else {
            return;
        };
        array.attach_object_classes(self.object_class_view);
        let mut grew = false;
        if index >= self.objects.len() {
            self.objects.resize_with(index + 1, || None);
            self.headers.resize(index + 1, JitArrayHeader::default());
            grew = true;
        }
        self.headers[index] = array.header();
        self.objects[index] = Some(array);
        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        if grew {
            self.sync_jit_heap_view();
        }
        #[cfg(not(all(feature = "jit", not(target_family = "wasm"))))]
        let _ = grew;
    }

    pub(super) fn insert_for_value(&mut self, receiver: &DexValue, mut array: RuntimeArray) {
        if let DexValue::Object(object) = receiver {
            self.insert_object(object.id, array);
        } else {
            array.attach_object_classes(self.object_class_view);
            self.references.insert(map_identity_key(receiver), array);
        }
    }

    pub(super) fn insert(&mut self, key: String, values: Vec<DexValue>) {
        let array = RuntimeArray::object_from_values(values, self.object_class_view);
        if let Some(Ok(id)) = parse_owner(&key) {
            self.insert_object(id, array);
        } else {
            self.references.insert(key, array);
        }
    }

    #[inline]
    pub(super) fn get_by_id(&self, id: u64) -> Option<&RuntimeArray> {
        let index = usize::try_from(id).ok()?;
        self.objects.get(index)?.as_ref()
    }

    #[inline]
    pub(super) fn get_by_id_mut(&mut self, id: u64) -> Option<&mut RuntimeArray> {
        let index = usize::try_from(id).ok()?;
        self.objects.get_mut(index)?.as_mut()
    }

    #[inline]
    pub(super) fn get_by_value(&self, array: &DexValue) -> Option<&RuntimeArray> {
        if let DexValue::Object(object) = array {
            self.get_by_id(object.id)
        } else {
            self.references.get(&map_identity_key(array))
        }
    }

    #[inline]
    pub(super) fn get_by_value_mut(&mut self, array: &DexValue) -> Option<&mut RuntimeArray> {
        if let DexValue::Object(object) = array {
            self.get_by_id_mut(object.id)
        } else {
            self.references.get_mut(&map_identity_key(array))
        }
    }

    #[cfg(test)]
    pub(super) fn get_values(&self, key: &str) -> Option<Vec<DexValue>> {
        self.get(key).map(RuntimeArray::to_dex_values)
    }

    pub(super) fn get(&self, key: &str) -> Option<&RuntimeArray> {
        match parse_owner(key) {
            Some(Ok(id)) => self.get_by_id(id),
            _ => self.references.get(key),
        }
    }

    pub(super) fn find_matching_key(
        &self,
        mut matches: impl FnMut(&str) -> bool,
    ) -> Option<&RuntimeArray> {
        for (id, entry) in self.objects.iter().enumerate() {
            if let Some(array) = entry {
                let key = format!("object:{id}");
                if matches(&key) {
                    return Some(array);
                }
            }
        }
        for (key, array) in &self.references {
            if matches(key) {
                return Some(array);
            }
        }
        None
    }

    #[inline]
    pub(super) fn len_by_id(&self, id: u64) -> Option<usize> {
        self.get_by_id(id).map(RuntimeArray::len)
    }

    #[inline]
    pub(super) fn read_value_by_id(&self, id: u64, index: usize) -> Option<DexValue> {
        self.get_by_id(id)?.get_value(index)
    }

    #[inline]
    pub(super) fn read_int_by_id(&self, id: u64, index: usize) -> Option<i32> {
        self.get_by_id(id)?.get_int(index)
    }

    #[inline]
    pub(super) fn read_long_by_id(&self, id: u64, index: usize) -> Option<i64> {
        self.get_by_id(id)?.get_long(index)
    }

    #[inline]
    pub(super) fn set_value_by_id(&mut self, id: u64, index: usize, value: DexValue) -> bool {
        let Ok(slot_idx) = usize::try_from(id) else {
            return false;
        };
        let Some(Some(array)) = self.objects.get_mut(slot_idx) else {
            return false;
        };
        let Some(promoted) = array.set_value(index, value) else {
            return false;
        };
        if promoted {
            array.attach_object_classes(self.object_class_view);
            self.headers[slot_idx] = array.header();
        }
        true
    }

    #[inline]
    pub(super) fn set_int_by_id(&mut self, id: u64, index: usize, value: i32) -> bool {
        let Some(array) = self.get_by_id_mut(id) else {
            return false;
        };
        array.set_int(index, value)
    }

    #[inline]
    pub(super) fn set_long_by_id(&mut self, id: u64, index: usize, value: i64) -> bool {
        let Some(array) = self.get_by_id_mut(id) else {
            return false;
        };
        array.set_long(index, value)
    }

    #[inline]
    pub(super) fn set_object_id_by_id(&mut self, id: u64, index: usize, object_id: u64) -> bool {
        let Some(array) = self.get_by_id_mut(id) else {
            return false;
        };
        array.set_object_id(index, object_id)
    }

    #[inline]
    pub(super) fn set_null_by_id(&mut self, id: u64, index: usize) -> bool {
        let Some(array) = self.get_by_id_mut(id) else {
            return false;
        };
        array.set_null(index)
    }

    pub(super) fn set_value_for_array(
        &mut self,
        array: &DexValue,
        index: usize,
        value: DexValue,
    ) -> bool {
        if let DexValue::Object(object) = array {
            self.set_value_by_id(object.id, index, value)
        } else if let Some(entry) = self.references.get_mut(&map_identity_key(array)) {
            match entry.set_value(index, value) {
                Some(true) => {
                    entry.attach_object_classes(self.object_class_view);
                    true
                }
                Some(false) => true,
                None => false,
            }
        } else {
            false
        }
    }
}

pub(super) const CANVAS_BITMAP_FIELD_SIGNATURE: &str =
    "Landroid/graphics/Canvas;.bitmap:Landroid/graphics/Bitmap;";

fn is_preference_group_children_field(field_signature: &str) -> bool {
    matches!(
        field_signature,
        "Landroidx/preference/PreferenceGroup;.mPreferences:Ljava/util/List;"
            | "Landroidx/preference/PreferenceGroup;.N:Ljava/util/ArrayList;"
    )
}

#[derive(Debug)]
pub(super) struct InstanceFieldStore {
    objects: Vec<Option<ObjectData>>,
    headers: Vec<JitObjectHeader>,
    object_classes: Vec<Option<Rc<str>>>,
    object_class_view: *mut ObjectClassView,
    class_indices: crate::fxhash::FxHashMap<String, u32>,
    defined_class_layouts: crate::fxhash::FxHashSet<String>,
    layouts: Vec<FieldLayout>,
    preference_group_owners: Vec<u64>,
    preference_group_owner_set: crate::fxhash::FxHashSet<u64>,
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    jit_heap_view: *mut JitHeapView,
}

impl Default for InstanceFieldStore {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            headers: Vec::new(),
            object_classes: Vec::new(),
            object_class_view: std::ptr::null_mut(),
            class_indices: crate::fxhash::FxHashMap::default(),
            defined_class_layouts: crate::fxhash::FxHashSet::default(),
            layouts: Vec::new(),
            preference_group_owners: Vec::new(),
            preference_group_owner_set: crate::fxhash::FxHashSet::default(),
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            jit_heap_view: std::ptr::null_mut(),
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct ReferenceFieldStore {
    fields: crate::fxhash::FxHashMap<String, crate::fxhash::FxHashMap<String, DexValue>>,
    preference_group_references: crate::fxhash::FxHashSet<String>,
}

#[derive(Debug)]
pub(super) struct FieldLayout {
    class_descriptor: Rc<str>,
    slots: crate::fxhash::FxHashMap<String, u16>,
    signatures: Vec<String>,
    has_preference_group_children: bool,
}

impl FieldLayout {
    fn new(class_descriptor: &str) -> Self {
        Self {
            class_descriptor: Rc::from(class_descriptor),
            slots: crate::fxhash::FxHashMap::default(),
            signatures: Vec::new(),
            has_preference_group_children: false,
        }
    }
}

#[derive(Debug)]
struct ObjectData {
    class_descriptor: Option<Rc<str>>,
    storage: FieldStorage,
}

#[derive(Debug)]
enum FieldStorage {
    Slots {
        layout: u32,
        tags: Vec<u8>,
        words: Vec<u64>,
        boxed: Vec<Option<std::rc::Rc<str>>>,
    },
    Map(crate::fxhash::FxHashMap<String, DexValue>),
}

#[inline]
fn decode_slot_value(
    tags: &[u8],
    words: &[u64],
    boxed: &[Option<std::rc::Rc<str>>],
    object_classes: &[Option<Rc<str>>],
    slot: usize,
) -> Option<DexValue> {
    let tag = *tags.get(slot)?;
    if tag == FIELD_TAG_UNSET {
        return None;
    }
    let word = *words.get(slot)?;
    match tag {
        FIELD_TAG_NULL => Some(DexValue::Null),
        FIELD_TAG_INT => Some(DexValue::Int(word as u32 as i32)),
        FIELD_TAG_LONG => Some(DexValue::Long(word as i64)),
        FIELD_TAG_FLOAT => Some(DexValue::Float(f32::from_bits(word as u32))),
        FIELD_TAG_STRING => Some(DexValue::String(boxed.get(slot)?.as_ref()?.clone())),
        FIELD_TAG_REFERENCE => Some(DexValue::Reference(boxed.get(slot)?.as_ref()?.clone())),
        FIELD_TAG_OBJECT => {
            let class_descriptor = object_classes.get(word as usize)?.as_ref()?.clone();
            Some(DexValue::Object(DexObjectRef {
                id: word,
                class_descriptor,
            }))
        }
        FIELD_TAG_BOXED_OBJECT => Some(DexValue::Object(DexObjectRef {
            id: word,
            class_descriptor: boxed.get(slot)?.as_ref()?.clone(),
        })),
        _ => None,
    }
}

#[inline]
fn write_slot_value(
    tags: &mut Vec<u8>,
    words: &mut Vec<u64>,
    boxed: &mut Vec<Option<std::rc::Rc<str>>>,
    object_classes: &[Option<Rc<str>>],
    slot: usize,
    layout_slots: usize,
    value: DexValue,
) -> bool {
    let mut resized = false;
    if tags.len() <= slot {
        let target_len = (slot + 1).max(layout_slots);
        tags.resize(target_len, FIELD_TAG_UNSET);
        words.resize(target_len, 0);
        resized = true;
    }
    match value {
        DexValue::Uninitialized => {
            tags[slot] = FIELD_TAG_UNSET;
            words[slot] = 0;
            if let Some(entry) = boxed.get_mut(slot) {
                *entry = None;
            }
        }
        DexValue::Null => {
            tags[slot] = FIELD_TAG_NULL;
            words[slot] = 0;
            if let Some(entry) = boxed.get_mut(slot) {
                *entry = None;
            }
        }
        DexValue::Int(v) => {
            tags[slot] = FIELD_TAG_INT;
            words[slot] = u64::from(v as u32);
            if let Some(entry) = boxed.get_mut(slot) {
                *entry = None;
            }
        }
        DexValue::Long(v) => {
            tags[slot] = FIELD_TAG_LONG;
            words[slot] = v as u64;
            if let Some(entry) = boxed.get_mut(slot) {
                *entry = None;
            }
        }
        DexValue::Float(v) => {
            tags[slot] = FIELD_TAG_FLOAT;
            words[slot] = u64::from(v.to_bits());
            if let Some(entry) = boxed.get_mut(slot) {
                *entry = None;
            }
        }
        DexValue::String(s) => {
            if boxed.len() <= slot {
                boxed.resize_with(slot + 1, || None);
            }
            tags[slot] = FIELD_TAG_STRING;
            words[slot] = 0;
            boxed[slot] = Some(s);
        }
        DexValue::Reference(r) => {
            if boxed.len() <= slot {
                boxed.resize_with(slot + 1, || None);
            }
            tags[slot] = FIELD_TAG_REFERENCE;
            words[slot] = 0;
            boxed[slot] = Some(r);
        }
        DexValue::Object(obj) => {
            let registered = usize::try_from(obj.id)
                .ok()
                .and_then(|idx| object_classes.get(idx))
                .and_then(Option::as_ref)
                .is_some_and(|rc| {
                    Rc::ptr_eq(rc, &obj.class_descriptor) || *rc == obj.class_descriptor
                });
            if registered {
                tags[slot] = FIELD_TAG_OBJECT;
                words[slot] = obj.id;
                if let Some(entry) = boxed.get_mut(slot) {
                    *entry = None;
                }
            } else {
                if boxed.len() <= slot {
                    boxed.resize_with(slot + 1, || None);
                }
                tags[slot] = FIELD_TAG_BOXED_OBJECT;
                words[slot] = obj.id;
                boxed[slot] = Some(obj.class_descriptor);
            }
        }
    }
    resized
}

#[inline]
fn slot_header(layout: u32, tags: &mut Vec<u8>, words: &mut Vec<u64>) -> JitObjectHeader {
    JitObjectHeader {
        tags: tags.as_mut_ptr(),
        words: words.as_mut_ptr(),
        layout,
        len: u32::try_from(tags.len()).unwrap_or(u32::MAX),
    }
}

// cite: art object-inl.h#GetField32, SetField32, GetFieldObject, SetFieldObject
#[derive(Clone, Copy)]
pub(super) enum OwnerRef<'a> {
    Object(u64),
    Reference(&'a str),
}

impl std::fmt::Display for OwnerRef<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OwnerRef::Object(id) => write!(f, "object:{id}"),
            OwnerRef::Reference(value) => write!(f, "reference:{value}"),
        }
    }
}

impl OwnerRef<'_> {
    #[cfg(test)]
    pub(super) fn matches_key(&self, key: &str) -> bool {
        match self {
            OwnerRef::Object(id) => key
                .strip_prefix("object:")
                .is_some_and(|rest| rest.parse() == Ok(*id)),
            OwnerRef::Reference(value) => key
                .strip_prefix("reference:")
                .is_some_and(|rest| rest == *value),
        }
    }

    pub(super) fn is_in_active_object_scope(&self, min_object_id: u64) -> bool {
        match self {
            OwnerRef::Object(id) => *id >= min_object_id,
            OwnerRef::Reference(_) => true,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct FieldsView<'a> {
    kind: FieldsViewKind<'a>,
}

#[derive(Clone, Copy)]
enum FieldsViewKind<'a> {
    Object {
        data: &'a ObjectData,
        layouts: &'a [FieldLayout],
        object_classes: &'a [Option<Rc<str>>],
    },
    Map(&'a crate::fxhash::FxHashMap<String, DexValue>),
}

pub(super) enum FieldsIter<'a> {
    Slots {
        layout: &'a FieldLayout,
        tags: &'a [u8],
        words: &'a [u64],
        boxed: &'a [Option<std::rc::Rc<str>>],
        object_classes: &'a [Option<Rc<str>>],
        index: usize,
    },
    Map(std::collections::hash_map::Iter<'a, String, DexValue>),
}

impl<'a> Iterator for FieldsIter<'a> {
    type Item = (&'a str, DexValue);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            FieldsIter::Slots {
                layout,
                tags,
                words,
                boxed,
                object_classes,
                index,
            } => loop {
                let slot = *index;
                if slot >= tags.len() {
                    return None;
                }
                *index += 1;
                let Some(value) = decode_slot_value(tags, words, boxed, object_classes, slot)
                else {
                    continue;
                };
                let signature = layout.signatures.get(slot)?;
                return Some((signature.as_str(), value));
            },
            FieldsIter::Map(iter) => iter
                .next()
                .map(|(key, value)| (key.as_str(), value.clone())),
        }
    }
}

impl<'a> FieldsView<'a> {
    fn object(
        data: &'a ObjectData,
        layouts: &'a [FieldLayout],
        object_classes: &'a [Option<Rc<str>>],
    ) -> Self {
        Self {
            kind: FieldsViewKind::Object {
                data,
                layouts,
                object_classes,
            },
        }
    }

    fn map(fields: &'a crate::fxhash::FxHashMap<String, DexValue>) -> Self {
        Self {
            kind: FieldsViewKind::Map(fields),
        }
    }

    pub(super) fn layout_index(&self) -> Option<u32> {
        let FieldsViewKind::Object { data, .. } = self.kind else {
            return None;
        };
        match &data.storage {
            FieldStorage::Slots { layout, .. } => Some(*layout),
            FieldStorage::Map(_) => None,
        }
    }

    pub(super) fn slot_of(&self, field_signature: &str) -> Option<u16> {
        let FieldsViewKind::Object { data, layouts, .. } = self.kind else {
            return None;
        };
        match &data.storage {
            FieldStorage::Slots { layout, .. } => layouts[*layout as usize]
                .slots
                .get(field_signature)
                .copied(),
            FieldStorage::Map(_) => None,
        }
    }

    pub(super) fn get_slot(&self, slot: u16) -> Option<DexValue> {
        let FieldsViewKind::Object {
            data,
            object_classes,
            ..
        } = self.kind
        else {
            return None;
        };
        match &data.storage {
            FieldStorage::Slots {
                tags, words, boxed, ..
            } => decode_slot_value(tags, words, boxed, object_classes, slot as usize),
            FieldStorage::Map(_) => None,
        }
    }

    pub(super) fn get(&self, field_signature: &str) -> Option<DexValue> {
        match self.kind {
            FieldsViewKind::Object {
                data,
                layouts,
                object_classes,
            } => match &data.storage {
                FieldStorage::Slots {
                    layout,
                    tags,
                    words,
                    boxed,
                } => {
                    let slot = *layouts[*layout as usize].slots.get(field_signature)?;
                    decode_slot_value(tags, words, boxed, object_classes, slot as usize)
                }
                FieldStorage::Map(map) => map.get(field_signature).cloned(),
            },
            FieldsViewKind::Map(fields) => fields.get(field_signature).cloned(),
        }
    }

    pub(super) fn iter(&self) -> FieldsIter<'a> {
        match self.kind {
            FieldsViewKind::Object {
                data,
                layouts,
                object_classes,
            } => match &data.storage {
                FieldStorage::Slots {
                    layout,
                    tags,
                    words,
                    boxed,
                } => FieldsIter::Slots {
                    layout: &layouts[*layout as usize],
                    tags,
                    words,
                    boxed,
                    object_classes,
                    index: 0,
                },
                FieldStorage::Map(map) => FieldsIter::Map(map.iter()),
            },
            FieldsViewKind::Map(fields) => FieldsIter::Map(fields.iter()),
        }
    }

    pub(super) fn values(&self) -> impl Iterator<Item = DexValue> + 'a {
        self.iter().map(|(_, value)| value)
    }
}

fn parse_owner(key: &str) -> Option<Result<u64, &str>> {
    if let Some(id) = key.strip_prefix("object:") {
        return id.parse().ok().map(Ok);
    }
    key.strip_prefix("reference:").map(Err)
}

impl ReferenceFieldStore {
    pub(super) fn reference_field(
        &self,
        reference: &str,
        field_signature: &str,
    ) -> Option<&DexValue> {
        self.fields.get(reference)?.get(field_signature)
    }

    pub(super) fn set_reference_field(
        &mut self,
        reference: &str,
        field_signature: &str,
        value: DexValue,
    ) {
        if is_preference_group_children_field(field_signature) {
            self.preference_group_references
                .insert(reference.to_owned());
        }
        self.fields
            .entry(reference.to_owned())
            .or_default()
            .insert(field_signature.to_owned(), value);
    }

    pub(super) fn remove_reference_field(
        &mut self,
        reference: &str,
        field_signature: &str,
    ) -> Option<DexValue> {
        self.fields.get_mut(reference)?.remove(field_signature)
    }

    pub(super) fn fields_of_reference(&self, reference: &str) -> Option<FieldsView<'_>> {
        self.fields.get(reference).map(FieldsView::map)
    }

    pub(super) fn iter_references(&self) -> impl Iterator<Item = (&str, FieldsView<'_>)> {
        self.fields
            .iter()
            .map(|(reference, fields)| (reference.as_str(), FieldsView::map(fields)))
    }

    pub(super) fn iter_preference_group_references(
        &self,
    ) -> impl Iterator<Item = (&str, FieldsView<'_>)> {
        self.preference_group_references
            .iter()
            .filter_map(|reference| {
                let fields = self.fields.get(reference)?;
                Some((reference.as_str(), FieldsView::map(fields)))
            })
    }
}

impl InstanceFieldStore {
    fn record_preference_group_owner(&mut self, id: u64) {
        if self.preference_group_owner_set.insert(id) {
            self.preference_group_owners.push(id);
        }
    }

    fn layout_index(&mut self, class_descriptor: &str) -> u32 {
        if let Some(index) = self.class_indices.get(class_descriptor) {
            return *index;
        }
        let index = self.layouts.len() as u32;
        self.layouts.push(FieldLayout::new(class_descriptor));
        self.class_indices
            .insert(class_descriptor.to_owned(), index);
        index
    }

    fn slot_for(&mut self, layout_id: u32, field_signature: &str) -> u16 {
        let layout = &mut self.layouts[layout_id as usize];
        if let Some(slot) = layout.slots.get(field_signature) {
            return *slot;
        }
        let slot = layout.signatures.len() as u16;
        layout.signatures.push(field_signature.to_owned());
        layout.slots.insert(field_signature.to_owned(), slot);
        if is_preference_group_children_field(field_signature)
            && !layout.has_preference_group_children
        {
            layout.has_preference_group_children = true;
            for (id, entry) in self.objects.iter().enumerate() {
                if matches!(
                    entry,
                    Some(ObjectData {
                        storage: FieldStorage::Slots { layout, .. },
                        ..
                    }) if *layout == layout_id
                ) {
                    let owner_id = id as u64;
                    if self.preference_group_owner_set.insert(owner_id) {
                        self.preference_group_owners.push(owner_id);
                    }
                }
            }
        }
        slot
    }

    fn object_data(&self, id: u64) -> Option<&ObjectData> {
        self.objects.get(id as usize)?.as_ref()
    }

    #[inline]
    pub(super) fn object_class_rc(&self, id: u64) -> Option<Rc<str>> {
        self.object_data(id)?.class_descriptor.clone()
    }

    #[inline]
    pub(super) fn object_layout(&self, id: u64) -> Option<u32> {
        match &self.object_data(id)?.storage {
            FieldStorage::Slots { layout, .. } => Some(*layout),
            FieldStorage::Map(_) => None,
        }
    }

    pub(super) fn class_layout_defined(&self, class_descriptor: &str) -> bool {
        self.defined_class_layouts.contains(class_descriptor)
    }

    pub(super) fn define_class_layout(
        &mut self,
        class_descriptor: &str,
        field_signatures: &[Rc<str>],
    ) {
        let layout = self.layout_index(class_descriptor);
        for signature in field_signatures {
            self.slot_for(layout, signature);
        }
        self.defined_class_layouts
            .insert(class_descriptor.to_owned());
    }

    pub(super) fn class_field_slot(
        &self,
        class_descriptor: &str,
        field_signature: &str,
    ) -> Option<(u32, u16)> {
        let layout = *self.class_indices.get(class_descriptor)?;
        let slot = *self.layouts[layout as usize].slots.get(field_signature)?;
        Some((layout, slot))
    }

    pub(super) fn attach_object_class_view(&mut self, view: *mut ObjectClassView) {
        self.object_class_view = view;
        self.sync_object_class_view();
    }

    #[inline]
    fn sync_object_class_view(&self) {
        if !self.object_class_view.is_null() {
            unsafe {
                (*self.object_class_view).ptr = self.object_classes.as_ptr();
                (*self.object_class_view).len = self.object_classes.len();
            }
        }
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    pub(super) fn attach_jit_heap_view(&mut self, view: *mut JitHeapView) {
        self.jit_heap_view = view;
        self.sync_jit_heap_view();
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[inline]
    fn sync_jit_heap_view(&self) {
        if !self.jit_heap_view.is_null() {
            unsafe {
                (*self.jit_heap_view).objects_ptr = self.headers.as_ptr();
                (*self.jit_heap_view).objects_len = self.headers.len();
            }
        }
    }

    pub(super) fn register_object_id(&mut self, id: u64, class_descriptor: &str) -> Rc<str> {
        let layout = self.layout_index(class_descriptor);
        let has_preference_group_children =
            self.layouts[layout as usize].has_preference_group_children;
        let class_rc = Rc::clone(&self.layouts[layout as usize].class_descriptor);
        let index = id as usize;
        let mut grew = false;
        if self.objects.len() <= index {
            self.objects.resize_with(index + 1, || None);
            self.headers.resize(index + 1, JitObjectHeader::default());
            self.object_classes.resize_with(index + 1, || None);
            grew = true;
        }
        self.object_classes[index] = Some(Rc::clone(&class_rc));
        match &mut self.objects[index] {
            Some(data) => data.class_descriptor = Some(Rc::clone(&class_rc)),
            slot @ None => {
                *slot = Some(ObjectData {
                    class_descriptor: Some(Rc::clone(&class_rc)),
                    storage: FieldStorage::Slots {
                        layout,
                        tags: Vec::new(),
                        words: Vec::new(),
                        boxed: Vec::new(),
                    },
                });
            }
        }
        if has_preference_group_children {
            self.record_preference_group_owner(id);
        }
        if grew {
            self.sync_object_class_view();
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            self.sync_jit_heap_view();
        }
        class_rc
    }

    pub(super) fn object_field(&self, id: u64, field_signature: &str) -> Option<DexValue> {
        let data = self.object_data(id)?;
        match &data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                boxed,
            } => {
                let slot = *self.layouts[*layout as usize].slots.get(field_signature)?;
                decode_slot_value(tags, words, boxed, &self.object_classes, slot as usize)
            }
            FieldStorage::Map(map) => map.get(field_signature).cloned(),
        }
    }

    #[inline]
    pub(super) fn object_field_if_layout(
        &self,
        id: u64,
        expected_layout: u32,
        slot: u16,
    ) -> Option<DexValue> {
        let data = self.object_data(id)?;
        match &data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                boxed,
            } if *layout == expected_layout => {
                decode_slot_value(tags, words, boxed, &self.object_classes, slot as usize)
            }
            _ => None,
        }
    }

    #[inline]
    pub(super) fn object_field_tag_word_if_layout(
        &self,
        id: u64,
        expected_layout: u32,
        slot: u16,
    ) -> Option<(u8, u64)> {
        let data = self.object_data(id)?;
        match &data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                ..
            } if *layout == expected_layout => {
                let idx = slot as usize;
                let tag = *tags.get(idx)?;
                if tag == FIELD_TAG_UNSET {
                    return None;
                }
                Some((tag, *words.get(idx)?))
            }
            _ => None,
        }
    }

    #[inline]
    pub(super) fn set_object_field_if_layout(
        &mut self,
        id: u64,
        expected_layout: u32,
        slot: u16,
        value: DexValue,
    ) -> bool {
        let index = id as usize;
        let Some(Some(data)) = self.objects.get_mut(index) else {
            return false;
        };
        match &mut data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                boxed,
            } if *layout == expected_layout => {
                let layout_slots = self
                    .layouts
                    .get(*layout as usize)
                    .map_or(0, |entry| entry.signatures.len());
                if write_slot_value(
                    tags,
                    words,
                    boxed,
                    &self.object_classes,
                    slot as usize,
                    layout_slots,
                    value,
                ) {
                    self.headers[index] = slot_header(*layout, tags, words);
                }
                true
            }
            _ => false,
        }
    }

    #[inline]
    pub(super) fn set_object_field_tag_word_if_layout(
        &mut self,
        id: u64,
        expected_layout: u32,
        slot: u16,
        tag: u8,
        word: u64,
    ) -> bool {
        let index = id as usize;
        let Some(Some(data)) = self.objects.get_mut(index) else {
            return false;
        };
        match &mut data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                boxed,
            } if *layout == expected_layout => {
                let slot_idx = slot as usize;
                let mut resized = false;
                if tags.len() <= slot_idx {
                    let layout_slots = self
                        .layouts
                        .get(*layout as usize)
                        .map_or(0, |entry| entry.signatures.len());
                    let target_len = (slot_idx + 1).max(layout_slots);
                    tags.resize(target_len, FIELD_TAG_UNSET);
                    words.resize(target_len, 0);
                    resized = true;
                }
                tags[slot_idx] = tag;
                words[slot_idx] = word;
                if let Some(entry) = boxed.get_mut(slot_idx) {
                    if entry.is_some() {
                        *entry = None;
                    }
                }
                if resized {
                    self.headers[index] = slot_header(*layout, tags, words);
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn object_field_slot(&self, id: u64, slot: u16) -> Option<DexValue> {
        let data = self.object_data(id)?;
        match &data.storage {
            FieldStorage::Slots {
                tags, words, boxed, ..
            } => decode_slot_value(tags, words, boxed, &self.object_classes, slot as usize),
            FieldStorage::Map(_) => None,
        }
    }

    pub(super) fn object_field_cached(
        &self,
        id: u64,
        field_signature: &str,
        ic: &mut Option<(u32, u16)>,
    ) -> Option<DexValue> {
        let data = self.object_data(id)?;
        match &data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                boxed,
            } => {
                if let Some((ic_layout, ic_slot)) = ic {
                    if *ic_layout == *layout {
                        return decode_slot_value(
                            tags,
                            words,
                            boxed,
                            &self.object_classes,
                            *ic_slot as usize,
                        );
                    }
                }
                let slot = *self.layouts[*layout as usize].slots.get(field_signature)?;
                *ic = Some((*layout, slot));
                decode_slot_value(tags, words, boxed, &self.object_classes, slot as usize)
            }
            FieldStorage::Map(map) => map.get(field_signature).cloned(),
        }
    }

    pub(super) fn set_object_field_cached(
        &mut self,
        id: u64,
        field_signature: &str,
        value: DexValue,
        ic: &mut Option<(u32, u16)>,
    ) {
        let index = id as usize;
        if is_preference_group_children_field(field_signature) {
            self.record_preference_group_owner(id);
        }
        let mut grew = false;
        if self.objects.len() <= index {
            self.objects.resize_with(index + 1, || None);
            self.headers.resize(index + 1, JitObjectHeader::default());
            self.object_classes.resize_with(index + 1, || None);
            grew = true;
        }
        let assigned = match &self.objects[index] {
            Some(ObjectData {
                storage: FieldStorage::Slots { layout, .. },
                ..
            }) => {
                let layout = *layout;
                let slot = match ic {
                    Some((ic_layout, ic_slot)) if *ic_layout == layout => *ic_slot,
                    _ => {
                        let slot = self.slot_for(layout, field_signature);
                        *ic = Some((layout, slot));
                        slot
                    }
                };
                Some((layout, slot))
            }
            _ => None,
        };
        let layout_slots = assigned
            .and_then(|(layout, _)| self.layouts.get(layout as usize))
            .map_or(0, |entry| entry.signatures.len());
        match (&mut self.objects[index], assigned) {
            (
                Some(ObjectData {
                    storage:
                        FieldStorage::Slots {
                            layout,
                            tags,
                            words,
                            boxed,
                        },
                    ..
                }),
                Some((_, slot)),
            ) => {
                if write_slot_value(
                    tags,
                    words,
                    boxed,
                    &self.object_classes,
                    slot as usize,
                    layout_slots,
                    value,
                ) {
                    self.headers[index] = slot_header(*layout, tags, words);
                }
            }
            (
                Some(ObjectData {
                    storage: FieldStorage::Map(map),
                    ..
                }),
                _,
            ) => {
                map.insert(field_signature.to_owned(), value);
            }
            (slot @ None, _) => {
                let mut map = crate::fxhash::FxHashMap::default();
                map.insert(field_signature.to_owned(), value);
                *slot = Some(ObjectData {
                    class_descriptor: None,
                    storage: FieldStorage::Map(map),
                });
            }
            (Some(_), _) => {}
        }
        if grew {
            self.sync_object_class_view();
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            self.sync_jit_heap_view();
        }
    }

    pub(super) fn set_object_field_slot(&mut self, id: u64, slot: u16, value: DexValue) -> bool {
        let index = id as usize;
        let layout_slots = match self.objects.get(index).and_then(Option::as_ref) {
            Some(ObjectData {
                storage: FieldStorage::Slots { layout, .. },
                ..
            }) => self
                .layouts
                .get(*layout as usize)
                .map_or(0, |entry| entry.signatures.len()),
            _ => return false,
        };
        let Some(data) = self.objects.get_mut(index).and_then(Option::as_mut) else {
            return false;
        };
        let FieldStorage::Slots {
            layout,
            tags,
            words,
            boxed,
        } = &mut data.storage
        else {
            return false;
        };
        if write_slot_value(
            tags,
            words,
            boxed,
            &self.object_classes,
            slot as usize,
            layout_slots,
            value,
        ) {
            self.headers[index] = slot_header(*layout, tags, words);
        }
        true
    }

    pub(super) fn get(&self, key: &(String, String)) -> Option<DexValue> {
        self.get_field(&key.0, &key.1)
    }

    pub(super) fn get_field(&self, owner_key: &str, field_signature: &str) -> Option<DexValue> {
        let Ok(id) = parse_owner(owner_key)? else {
            return None;
        };
        self.object_field(id, field_signature)
    }

    pub(super) fn remove_object_field(
        &mut self,
        id: u64,
        field_signature: &str,
    ) -> Option<DexValue> {
        let data = self.objects.get_mut(id as usize)?.as_mut()?;
        match &mut data.storage {
            FieldStorage::Slots {
                layout,
                tags,
                words,
                boxed,
            } => {
                let slot = *self.layouts[*layout as usize].slots.get(field_signature)? as usize;
                let previous = decode_slot_value(tags, words, boxed, &self.object_classes, slot)?;
                tags[slot] = FIELD_TAG_UNSET;
                words[slot] = 0;
                if let Some(entry) = boxed.get_mut(slot) {
                    *entry = None;
                }
                Some(previous)
            }
            FieldStorage::Map(map) => map.remove(field_signature),
        }
    }

    #[cfg(test)]
    pub(super) fn iter_objects(&self) -> impl Iterator<Item = (OwnerRef<'_>, FieldsView<'_>)> {
        let layouts = self.layouts.as_slice();
        let object_classes = self.object_classes.as_slice();
        self.objects
            .iter()
            .enumerate()
            .filter_map(move |(id, entry)| {
                let data = entry.as_ref()?;
                Some((
                    OwnerRef::Object(id as u64),
                    FieldsView::object(data, layouts, object_classes),
                ))
            })
    }

    pub(super) fn iter_preference_group_objects(
        &self,
    ) -> impl Iterator<Item = (OwnerRef<'_>, FieldsView<'_>)> {
        let layouts = self.layouts.as_slice();
        let object_classes = self.object_classes.as_slice();
        let objects = self.objects.as_slice();
        self.preference_group_owners
            .iter()
            .copied()
            .filter_map(move |id| {
                let data = objects.get(id as usize)?.as_ref()?;
                Some((
                    OwnerRef::Object(id),
                    FieldsView::object(data, layouts, object_classes),
                ))
            })
    }

    pub(super) fn fields_of_object(&self, id: u64) -> Option<FieldsView<'_>> {
        let data = self.object_data(id)?;
        Some(FieldsView::object(
            data,
            &self.layouts,
            &self.object_classes,
        ))
    }
}

#[derive(Debug, Default)]
pub(super) struct StaticFieldStore {
    classes: HashMap<String, RuntimeClassStaticFields>,
}

impl StaticFieldStore {
    pub(super) fn class_layout_defined(&self, class_descriptor: &str) -> bool {
        self.classes
            .get(class_descriptor)
            .is_some_and(|class| class.layout_defined)
    }

    pub(super) fn define_class_layout(
        &mut self,
        class_descriptor: &str,
        field_signatures: &[Rc<str>],
    ) {
        let class = self.classes.entry(class_descriptor.to_owned()).or_default();
        if class.layout_defined {
            return;
        }
        for signature in field_signatures {
            class.slot_for(signature);
        }
        class.layout_defined = true;
    }

    pub(super) fn class_field_slot(
        &self,
        class_descriptor: &str,
        field_signature: &str,
    ) -> Option<u16> {
        self.classes.get(class_descriptor)?.slot_of(field_signature)
    }

    pub(super) fn get_by_signature(
        &self,
        class_descriptor: &str,
        field_signature: &str,
    ) -> Option<&DexValue> {
        self.classes.get(class_descriptor)?.get(field_signature)
    }

    pub(super) fn get(&self, field: &DexFieldId) -> Option<&DexValue> {
        self.get_by_signature(&field.class_descriptor, &field.display_signature())
    }

    pub(super) fn get_slot(&self, class_descriptor: &str, slot: u16) -> Option<&DexValue> {
        self.classes.get(class_descriptor)?.get_slot(slot)
    }

    pub(super) fn set_slot(&mut self, class_descriptor: &str, slot: u16, value: DexValue) -> bool {
        self.classes
            .entry(class_descriptor.to_owned())
            .or_default()
            .set_slot(slot, value)
    }

    pub(super) fn insert(&mut self, field: &DexFieldId, value: DexValue) -> Option<DexValue> {
        self.classes
            .entry(field.class_descriptor.clone())
            .or_default()
            .insert(field.display_signature(), value)
    }
}

#[derive(Debug, Default)]
struct RuntimeClassStaticFields {
    layout_defined: bool,
    signatures: Vec<String>,
    slots: HashMap<String, u16>,
    values: Vec<Option<DexValue>>,
}

impl RuntimeClassStaticFields {
    fn slot_for(&mut self, field_signature: &str) -> u16 {
        if let Some(slot) = self.slots.get(field_signature) {
            return *slot;
        }
        let slot = self.signatures.len() as u16;
        self.signatures.push(field_signature.to_owned());
        self.slots.insert(field_signature.to_owned(), slot);
        slot
    }

    fn slot_of(&self, field_signature: &str) -> Option<u16> {
        self.slots.get(field_signature).copied()
    }

    fn get(&self, field_signature: &str) -> Option<&DexValue> {
        let slot = self.slot_of(field_signature)?;
        self.get_slot(slot)
    }

    fn get_slot(&self, slot: u16) -> Option<&DexValue> {
        self.values.get(slot as usize)?.as_ref()
    }

    fn set_slot(&mut self, slot: u16, value: DexValue) -> bool {
        let slot = slot as usize;
        if self.values.len() <= slot {
            self.values.resize_with(slot + 1, || None);
        }
        self.values[slot] = Some(value);
        true
    }

    fn insert(&mut self, field_signature: String, value: DexValue) -> Option<DexValue> {
        let slot = self.slot_for(&field_signature);
        let old = self.get_slot(slot).cloned();
        self.set_slot(slot, value);
        old
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct AndroidMatrixState {
    pub(super) values: [f32; 9],
}

impl AndroidMatrixState {
    pub(super) fn identity() -> Self {
        Self {
            values: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SharedPreferencesEditorState {
    pub(super) preferences_key: String,
    pub(super) clear_first: bool,
    pub(super) changes: Vec<SharedPreferencesEditorChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InputStreamState {
    pub(super) bytes: Vec<u8>,
    pub(super) position: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct NumberFormatState {
    pub(super) minimum_fraction_digits: u32,
    pub(super) maximum_fraction_digits: u32,
    pub(super) grouping_used: bool,
}

impl Default for NumberFormatState {
    fn default() -> Self {
        Self {
            minimum_fraction_digits: 0,
            maximum_fraction_digits: 3,
            grouping_used: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum SharedPreferencesEditorChange {
    Put { key: String, value: DexValue },
    Remove { key: String },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct StringReaderState {
    pub(super) units: Vec<u16>,
    pub(super) position: usize,
    pub(super) closed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SpannableSpanState {
    pub(super) value: DexValue,
    pub(super) start: i32,
    pub(super) end: i32,
    pub(super) flags: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct XmlParserState {
    pub(super) resource_id: i32,
    pub(super) events: Vec<XmlEvent>,
    pub(super) position: XmlParserPosition,
    pub(super) closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeMenu {
    pub(super) resource_id: i32,
    pub(super) items: Vec<RuntimeMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeMenuItem {
    pub(super) item_id: i32,
    pub(super) title: String,
    pub(super) enabled: bool,
    pub(super) visible: bool,
    pub(super) on_click: Option<String>,
    pub(super) icon_resource: Option<i32>,
    pub(super) show_as_action: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InflatedPreference {
    pub(super) key: Option<String>,
    pub(super) title: String,
    pub(super) summary: Option<String>,
    pub(super) icon_resource_id: Option<u32>,
    pub(super) class_descriptor: String,
    pub(super) kind: crate::dex_run::DexPreferenceKind,
    pub(super) depth: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RuntimeMenuOverlay {
    pub(super) popup_key: String,
    pub(super) anchor_view_id: Option<i32>,
    pub(super) list_view: DexValue,
    pub(super) items: Vec<RuntimeMenuOverlayItem>,
    pub(super) menu_item_click_listener: Option<DexValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeMenuOverlayItem {
    pub(super) item_id: i32,
    pub(super) title: String,
    pub(super) enabled: bool,
    pub(super) position: i32,
    pub(super) on_click: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeDialogOverlay {
    pub(super) dialog_key: String,
    pub(super) title: Option<String>,
    pub(super) content_layouts: Vec<i32>,
    pub(super) items: Vec<RuntimeDialogItem>,
    pub(super) buttons: Vec<RuntimeDialogButton>,
    pub(super) input_value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeDialogItem {
    pub(super) text: String,
    pub(super) enabled: bool,
    pub(super) selected: bool,
    pub(super) action: RuntimeDialogItemAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RuntimeDialogItemAction {
    ListPreferenceValue {
        preference_key: String,
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeDialogButton {
    pub(super) text: String,
    pub(super) enabled: bool,
    pub(super) action: RuntimeDialogButtonAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RuntimeDialogButtonAction {
    Dismiss,
    CommitEditTextPreference { preference_key: String },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RuntimeActivity {
    pub(super) class_descriptor: String,
    pub(super) receiver: DexValue,
    pub(super) method_signature: String,
    pub(super) result: String,
    pub(super) object_start: u64,
    pub(super) content_layout_start: usize,
    pub(super) inflated_layout_start: usize,
    pub(super) initial_inflated_layout_end: usize,
    pub(super) dialog_content_layout_start: usize,
    pub(super) runtime_view_root_start: usize,
    pub(super) view_lookup_start: usize,
    pub(super) saved_chrome: Option<SavedActivityChrome>,
    pub(super) result_target: Option<(DexValue, i32)>,
    pub(super) result_code: i32,
    pub(super) result_intent: Option<DexValue>,
    // cite: frameworks-base ActivityThread.java#performLaunchActivity
    pub(super) adapter_rows_snapshot: HashMap<i32, DexAdapterRows>,
    pub(super) adapter_item_clicks_snapshot: HashMap<i32, AdapterItemClick>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SavedActivityChrome {
    pub(super) action_bar_title: Option<String>,
    pub(super) action_bar_nav_icon: Option<i32>,
    pub(super) action_bar_nav_click: Option<DexValue>,
    pub(super) action_bar_present: bool,
    pub(super) action_bar_home_as_up: bool,
    pub(super) options_menu: Vec<RuntimeMenuItem>,
    pub(super) inflated_preferences: Vec<InflatedPreference>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum XmlParserPosition {
    StartDocument,
    Event(usize),
    EndDocument,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum MainThreadTask {
    LaunchActivity { class_descriptor: String },
    InvalidateOptionsMenu { activity: DexValue },
    StartThread { thread: DexValue },
}

fn handler_post_dispatch_order(left: &HandlerPost, right: &HandlerPost) -> std::cmp::Ordering {
    match (left.at_front, right.at_front) {
        (true, true) => right.sequence.cmp(&left.sequence),
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (false, false) => left.sequence.cmp(&right.sequence),
    }
}

fn choreographer_frame_callback_dispatch_order(
    left: &ChoreographerFrameCallback,
    right: &ChoreographerFrameCallback,
) -> std::cmp::Ordering {
    left.due_time_millis
        .cmp(&right.due_time_millis)
        .then_with(|| left.sequence.cmp(&right.sequence))
}

fn choreographer_runnable_callback_dispatch_order(
    left: &ChoreographerRunnableCallback,
    right: &ChoreographerRunnableCallback,
) -> std::cmp::Ordering {
    left.callback_type
        .cmp(&right.callback_type)
        .then_with(|| left.due_time_millis.cmp(&right.due_time_millis))
        .then_with(|| left.sequence.cmp(&right.sequence))
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct HandlerPost {
    pub(super) handler_key: String,
    pub(super) runnable: DexValue,
    pub(super) delay_millis: i64,
    pub(super) due_time_millis: i64,
    pub(super) sequence: u64,
    pub(super) at_front: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ChoreographerFrameCallback {
    pub(super) callback: DexValue,
    pub(super) due_time_millis: i64,
    pub(super) sequence: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ChoreographerRunnableCallback {
    pub(super) callback_type: i32,
    pub(super) action: DexValue,
    pub(super) token: DexValue,
    pub(super) due_time_millis: i64,
    pub(super) sequence: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct MainThreadWork {
    pub(super) tasks: Vec<MainThreadTask>,
    pub(super) handler_posts: Vec<HandlerPost>,
    pub(super) choreographer_callbacks: Vec<ChoreographerRunnableCallback>,
    pub(super) frame_callbacks: Vec<DexValue>,
    pub(super) thread_resumes: Vec<ThreadResume>,
}

fn runtime_value_is_object_like(value: &DexValue) -> bool {
    matches!(value, DexValue::Object(_) | DexValue::Reference(_))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ClassInitializationContinuation {
    pub(super) class_descriptor: String,
    pub(super) default_interfaces: Vec<String>,
    pub(super) next_interface_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum ParkedRuntimeAction {
    ContinueClassInitialization(ClassInitializationContinuation),
    FinishClassInitialization(String),
    InvokeExactVoid {
        method: DexMethodId,
        arguments: Vec<DexValue>,
    },
    InvokeBuiltinVoid {
        method: DexMethodId,
        invocation: DexInvocation,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ThreadResume {
    pub(super) thread: DexValue,
    pub(super) execution: DexParkedExecution,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ClassInitializationWaiter {
    pub(super) thread: DexValue,
    pub(super) execution: DexParkedExecution,
}

fn thread_storage_key(thread: &DexValue) -> Option<String> {
    match thread {
        DexValue::Object(object) => {
            Some(format!("object:{}:{}", object.id, object.class_descriptor))
        }
        DexValue::Reference(reference) => Some(format!("reference:{reference}")),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct TraversalRequest {
    pub(super) layout_requested: bool,
    pub(super) draw_requested: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuntimeCanvasFrame {
    pub(super) root_view_key: String,
    pub(super) class_descriptor: String,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) canvas_key: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum CanvasDrawOp {
    Save,
    Restore,
    Translate {
        dx: f32,
        dy: f32,
    },
    Scale {
        sx: f32,
        sy: f32,
    },
    Rotate {
        degrees: f32,
    },
    ConcatMatrix {
        matrix: DexValue,
    },
    ClipRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        op: DexValue,
    },
    ClipPath {
        ops: Vec<PathOp>,
        op: DexValue,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        paint: DexValue,
    },
    Rect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        paint: DexValue,
    },
    Circle {
        cx: f32,
        cy: f32,
        radius: f32,
        paint: DexValue,
    },
    RoundRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        rx: f32,
        ry: f32,
        paint: DexValue,
    },
    TextLayout {
        text: String,
        paint: DexValue,
        layout: DexValue,
    },
    Path {
        ops: Vec<PathOp>,
        paint: DexValue,
    },
    Bitmap {
        bitmap: DexValue,
        source: DexValue,
        destination: DexValue,
        paint: DexValue,
    },
    RenderNode {
        render_node: DexValue,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum PathOp {
    MoveTo {
        x: f32,
        y: f32,
    },
    LineTo {
        x: f32,
        y: f32,
    },
    RLineTo {
        dx: f32,
        dy: f32,
    },
    QuadTo {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    CubicTo {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
    },
    RCubicTo {
        dx1: f32,
        dy1: f32,
        dx2: f32,
        dy2: f32,
        dx3: f32,
        dy3: f32,
    },
    BooleanOp {
        left: Vec<PathOp>,
        right: Vec<PathOp>,
        op: PathBooleanOp,
    },
    // cite: frameworks-base Path.java#addRect, addRoundRect
    Rect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        clockwise: bool,
    },
    RoundRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        radii: Vec<f32>,
        clockwise: bool,
    },
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PathBooleanOp {
    Difference,
    Intersect,
    Union,
    Xor,
    ReverseDifference,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SqliteCursorState {
    pub(super) columns: Vec<String>,
    pub(super) rows: Vec<Vec<DexValue>>,
    pub(super) position: isize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RegexMatcherState {
    pub(super) pattern: String,
    pub(super) input: String,
    pub(super) search_start: usize,
    pub(super) last_groups: Vec<Option<RegexMatchRange>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RegexMatchRange {
    pub(super) start: usize,
    pub(super) end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct BootstrapFieldOwner {
    pub(super) value: DexValue,
    pub(super) class_descriptor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EnumRuntimeValue {
    pub(super) class_descriptor: String,
    pub(super) name: String,
    pub(super) ordinal: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MathContextRuntimeValue {
    pub(super) precision: i32,
    pub(super) rounding_mode: String,
}

#[derive(Debug)]
pub(super) struct ObjectMap<V> {
    by_id: crate::fxhash::FxHashMap<u64, V>,
    by_other: crate::fxhash::FxHashMap<String, V>,
}

impl<V> Default for ObjectMap<V> {
    fn default() -> Self {
        Self {
            by_id: crate::fxhash::FxHashMap::default(),
            by_other: crate::fxhash::FxHashMap::default(),
        }
    }
}

pub(super) enum ObjectMapEntry<'a, V> {
    Id(std::collections::hash_map::Entry<'a, u64, V>),
    Other(std::collections::hash_map::Entry<'a, String, V>),
}

impl<'a, V> ObjectMapEntry<'a, V> {
    pub(super) fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        match self {
            Self::Id(entry) => entry.or_default(),
            Self::Other(entry) => entry.or_default(),
        }
    }

    pub(super) fn or_insert(self, default: V) -> &'a mut V {
        match self {
            Self::Id(entry) => entry.or_insert(default),
            Self::Other(entry) => entry.or_insert(default),
        }
    }

    pub(super) fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Self::Id(entry) => entry.or_insert_with(default),
            Self::Other(entry) => entry.or_insert_with(default),
        }
    }
}

#[inline]
fn parse_object_id_key(key: &str) -> Option<u64> {
    key.strip_prefix("object:")?.parse::<u64>().ok()
}

impl<V> ObjectMap<V> {
    #[inline]
    pub(super) fn get_id(&self, id: u64) -> Option<&V> {
        self.by_id.get(&id)
    }

    #[inline]
    pub(super) fn get_id_mut(&mut self, id: u64) -> Option<&mut V> {
        self.by_id.get_mut(&id)
    }

    #[inline]
    pub(super) fn contains_id(&self, id: u64) -> bool {
        self.by_id.contains_key(&id)
    }

    #[inline]
    pub(super) fn insert_id(&mut self, id: u64, val: V) -> Option<V> {
        self.by_id.insert(id, val)
    }

    #[inline]
    pub(super) fn remove_id(&mut self, id: u64) -> Option<V> {
        self.by_id.remove(&id)
    }

    #[inline]
    pub(super) fn entry_id_or_default(&mut self, id: u64) -> &mut V
    where
        V: Default,
    {
        self.by_id.entry(id).or_default()
    }

    #[inline]
    pub(super) fn entry_id_or_insert(&mut self, id: u64, default: V) -> &mut V {
        self.by_id.entry(id).or_insert(default)
    }

    #[inline]
    pub(super) fn get_value(&self, value: &DexValue) -> Option<&V> {
        match value {
            DexValue::Object(obj) => self.by_id.get(&obj.id),
            other => self.by_other.get(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn get_value_mut(&mut self, value: &DexValue) -> Option<&mut V> {
        match value {
            DexValue::Object(obj) => self.by_id.get_mut(&obj.id),
            other => self.by_other.get_mut(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn insert_value(&mut self, value: &DexValue, val: V) -> Option<V> {
        match value {
            DexValue::Object(obj) => self.by_id.insert(obj.id, val),
            other => self.by_other.insert(map_identity_key(other), val),
        }
    }

    #[inline]
    pub(super) fn remove_value(&mut self, value: &DexValue) -> Option<V> {
        match value {
            DexValue::Object(obj) => self.by_id.remove(&obj.id),
            other => self.by_other.remove(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn contains_value(&self, value: &DexValue) -> bool {
        match value {
            DexValue::Object(obj) => self.by_id.contains_key(&obj.id),
            other => self.by_other.contains_key(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn entry_or_default_value(&mut self, value: &DexValue) -> &mut V
    where
        V: Default,
    {
        match value {
            DexValue::Object(obj) => self.by_id.entry(obj.id).or_default(),
            other => self.by_other.entry(map_identity_key(other)).or_default(),
        }
    }

    #[inline]
    pub(super) fn entry_or_insert_value(&mut self, value: &DexValue, default: V) -> &mut V {
        match value {
            DexValue::Object(obj) => self.by_id.entry(obj.id).or_insert(default),
            other => self
                .by_other
                .entry(map_identity_key(other))
                .or_insert(default),
        }
    }

    #[inline]
    pub(super) fn get(&self, key: &str) -> Option<&V> {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.get(&id);
        }
        self.by_other.get(key)
    }

    #[inline]
    pub(super) fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.get_mut(&id);
        }
        self.by_other.get_mut(key)
    }

    #[inline]
    pub(super) fn insert(&mut self, key: String, val: V) -> Option<V> {
        if let Some(id) = parse_object_id_key(&key) {
            return self.by_id.insert(id, val);
        }
        self.by_other.insert(key, val)
    }

    #[inline]
    pub(super) fn remove(&mut self, key: &str) -> Option<V> {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.remove(&id);
        }
        self.by_other.remove(key)
    }

    #[inline]
    pub(super) fn contains_key(&self, key: &str) -> bool {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.contains_key(&id);
        }
        self.by_other.contains_key(key)
    }

    #[inline]
    pub(super) fn entry(&mut self, key: String) -> ObjectMapEntry<'_, V> {
        if let Some(id) = parse_object_id_key(&key) {
            return ObjectMapEntry::Id(self.by_id.entry(id));
        }
        ObjectMapEntry::Other(self.by_other.entry(key))
    }

    #[allow(dead_code)]
    pub(super) fn is_empty(&self) -> bool {
        self.by_id.is_empty() && self.by_other.is_empty()
    }

    pub(super) fn iter_other(&self) -> impl Iterator<Item = (&str, &V)> {
        self.by_other
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }
}

impl<V> std::ops::Index<&str> for ObjectMap<V> {
    type Output = V;

    fn index(&self, key: &str) -> &Self::Output {
        self.get(key).expect("ObjectMap key not found")
    }
}

impl<V> std::ops::Index<&String> for ObjectMap<V> {
    type Output = V;

    fn index(&self, key: &String) -> &Self::Output {
        self.get(key.as_str()).expect("ObjectMap key not found")
    }
}

#[cfg(test)]
mod object_map_tests {
    use super::*;

    #[test]
    fn object_map_routes_objects_and_string_keys_to_same_slot() {
        let mut map = ObjectMap::<i32>::default();
        let obj = DexValue::Object(DexObjectRef {
            id: 42,
            class_descriptor: Rc::from("Ljava/lang/Object;"),
        });
        assert_eq!(map.insert_value(&obj, 7), None);
        assert_eq!(map.get_value(&obj), Some(&7));
        assert_eq!(map.get("object:42"), Some(&7));
        *map.entry("object:42".to_owned()).or_insert(0) += 3;
        assert_eq!(map.get_value(&obj), Some(&10));
        assert_eq!(map.remove("object:42"), Some(10));
        assert_eq!(map.get_value(&obj), None);

        let reference = DexValue::Reference(Rc::from("Landroid/view/View;:1"));
        assert_eq!(map.insert_value(&reference, 99), None);
        assert_eq!(map.get_value(&reference), Some(&99));
        assert_eq!(map.get("reference:Landroid/view/View;:1"), Some(&99));
    }
}
