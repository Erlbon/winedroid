use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::content::clipboard;
use crate::framework::android::view::key_event::read_key_event_data;
use crate::framework::helpers::map_identity_key;
use crate::framework::state::BaseInputConnectionData;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC, ACC_STATIC,
};
use crate::input_dispatcher::{
    dispatch_view_key_event, read_view_selection, read_view_text_string, write_view_selection,
    write_view_text_string,
};

// cite: frameworks-base InputType.java#InputType
// cite: frameworks-base InputConnection.java#InputConnection
// cite: frameworks-base BaseInputConnection.java#BaseInputConnection
// cite: frameworks-base InputConnectionWrapper.java#InputConnectionWrapper
// cite: frameworks-base EditorInfo.java#EditorInfo
// cite: frameworks-base InputMethodManager.java#InputMethodManager
// cite: frameworks-base CursorAnchorInfo.java#CursorAnchorInfo, Builder
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/InputType;",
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
        descriptor: "Landroid/view/inputmethod/InputConnection;",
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
        descriptor: "Landroid/view/inputmethod/BaseInputConnection;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/inputmethod/InputConnection;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BaseInputConnection.java#BaseInputConnection
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/View;Z)V",
                handler: base_ic_init,
            },
            // cite: frameworks-base BaseInputConnection.java#getEditable, beginBatchEdit, endBatchEdit, commitText, setComposingText, setComposingRegion, finishComposingText, deleteSurroundingText, deleteSurroundingTextInCodePoints, getTextBeforeCursor, getTextAfterCursor, getSelectedText, setSelection, sendKeyEvent, performEditorAction, performContextMenuAction
            MethodSpec {
                name: "getEditable",
                proto: "()Landroid/text/Editable;",
                handler: base_ic_get_editable,
            },
            MethodSpec {
                name: "beginBatchEdit",
                proto: "()Z",
                handler: base_ic_begin_batch_edit,
            },
            MethodSpec {
                name: "endBatchEdit",
                proto: "()Z",
                handler: base_ic_end_batch_edit,
            },
            MethodSpec {
                name: "commitText",
                proto: "(Ljava/lang/CharSequence;I)Z",
                handler: base_ic_commit_text,
            },
            MethodSpec {
                name: "setComposingText",
                proto: "(Ljava/lang/CharSequence;I)Z",
                handler: base_ic_set_composing_text,
            },
            MethodSpec {
                name: "setComposingRegion",
                proto: "(II)Z",
                handler: base_ic_set_composing_region,
            },
            MethodSpec {
                name: "finishComposingText",
                proto: "()Z",
                handler: base_ic_finish_composing_text,
            },
            MethodSpec {
                name: "deleteSurroundingText",
                proto: "(II)Z",
                handler: base_ic_delete_surrounding_text,
            },
            MethodSpec {
                name: "deleteSurroundingTextInCodePoints",
                proto: "(II)Z",
                handler: base_ic_delete_surrounding_text,
            },
            MethodSpec {
                name: "getTextBeforeCursor",
                proto: "(II)Ljava/lang/CharSequence;",
                handler: base_ic_get_text_before_cursor,
            },
            MethodSpec {
                name: "getTextAfterCursor",
                proto: "(II)Ljava/lang/CharSequence;",
                handler: base_ic_get_text_after_cursor,
            },
            MethodSpec {
                name: "getSelectedText",
                proto: "(I)Ljava/lang/CharSequence;",
                handler: base_ic_get_selected_text,
            },
            MethodSpec {
                name: "setSelection",
                proto: "(II)Z",
                handler: base_ic_set_selection,
            },
            MethodSpec {
                name: "sendKeyEvent",
                proto: "(Landroid/view/KeyEvent;)Z",
                handler: base_ic_send_key_event,
            },
            MethodSpec {
                name: "performEditorAction",
                proto: "(I)Z",
                handler: base_ic_perform_editor_action,
            },
            MethodSpec {
                name: "performContextMenuAction",
                proto: "(I)Z",
                handler: base_ic_perform_context_menu_action,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/InputConnectionWrapper;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/inputmethod/InputConnection;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base InputConnectionWrapper.java#InputConnectionWrapper
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/inputmethod/InputConnection;Z)V",
                handler: init,
            },
            // cite: frameworks-base InputConnectionWrapper.java#setTarget
            MethodSpec {
                name: "setTarget",
                proto: "(Landroid/view/inputmethod/InputConnection;)V",
                handler: set_target,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/EditorInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/text/InputType;", "Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base EditorInfo.java#setInitialSurroundingSubText, setInitialToolType, setSupportedHandwritingGestures
            MethodSpec {
                name: "setInitialSurroundingSubText",
                proto: "(Ljava/lang/CharSequence;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setInitialSurroundingText",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setInitialToolType",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setStylusHandwritingEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSupportedHandwritingGestures",
                proto: "(Ljava/util/List;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSupportedHandwritingGesturePreviews",
                proto: "(Ljava/util/Set;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/InputMethodManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base InputMethodManager.java#updateSelection, updateCursorAnchorInfo, updateExtractedText
            MethodSpec {
                name: "updateSelection",
                proto: "(Landroid/view/View;IIII)V",
                handler: imm_update_selection,
            },
            MethodSpec {
                name: "updateCursorAnchorInfo",
                proto: "(Landroid/view/View;Landroid/view/inputmethod/CursorAnchorInfo;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "updateExtractedText",
                proto: "(Landroid/view/View;ILandroid/view/inputmethod/ExtractedText;)V",
                handler: noop_void,
            },
            // cite: frameworks-base InputMethodManager.java#isActive
            MethodSpec {
                name: "isActive",
                proto: "(Landroid/view/View;)Z",
                handler: imm_is_active_view,
            },
            MethodSpec {
                name: "isActive",
                proto: "()Z",
                handler: imm_is_active,
            },
            // cite: frameworks-base InputMethodManager.java#restartInput
            MethodSpec {
                name: "restartInput",
                proto: "(Landroid/view/View;)V",
                handler: restart_input,
            },
            // cite: frameworks-base InputMethodManager.java#showSoftInput
            MethodSpec {
                name: "showSoftInput",
                proto: "(Landroid/view/View;I)Z",
                handler: show_soft_input,
            },
            MethodSpec {
                name: "showSoftInput",
                proto: "(Landroid/view/View;ILandroid/os/ResultReceiver;)Z",
                handler: show_soft_input,
            },
            // cite: frameworks-base InputMethodManager.java#hideSoftInputFromWindow, toggleSoftInput
            MethodSpec {
                name: "hideSoftInputFromWindow",
                proto: "(Landroid/os/IBinder;I)Z",
                handler: hide_soft_input,
            },
            MethodSpec {
                name: "hideSoftInputFromWindow",
                proto: "(Landroid/os/IBinder;ILandroid/os/ResultReceiver;)Z",
                handler: hide_soft_input,
            },
            MethodSpec {
                name: "hideSoftInputFromView",
                proto: "(Landroid/view/View;I)Z",
                handler: hide_soft_input,
            },
            MethodSpec {
                name: "toggleSoftInput",
                proto: "(II)V",
                handler: toggle_soft_input,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/CursorAnchorInfo$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base CursorAnchorInfo.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: cursor_anchor_builder_init,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn arg_text(call: &FrameworkCall<'_>, value: &DexValue) -> String {
    match value {
        DexValue::String(s) => s.to_string(),
        _ => {
            let key = map_identity_key(value);
            call.vm()
                .framework()
                .text
                .borrow()
                .string_values
                .get(&key)
                .cloned()
                .unwrap_or_default()
        }
    }
}

fn base_ic_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let full_editor = matches!(args[2], DexValue::Int(v) if v != 0);
    let key = map_identity_key(&args[0]);
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .input_connections
        .insert(
            key,
            BaseInputConnectionData {
                target_view: args[1].clone(),
                full_editor,
                batch_edit_nesting: 0,
                composing_start: None,
                composing_end: None,
            },
        );
    Ok(Some(DexExecutionResult::Void))
}

fn base_ic_get_editable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(receiver);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let text = read_view_text_string(call.vm(), &target);
    let editable = call
        .vm()
        .allocate_object("Landroid/text/SpannableStringBuilder;".to_owned());
    let ed_key = map_identity_key(&editable);
    call.vm()
        .framework()
        .text
        .borrow_mut()
        .string_values
        .insert(ed_key, text);
    Ok(Some(DexExecutionResult::Value(editable)))
}

fn base_ic_begin_batch_edit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.args().and_then(|a| a.first()) {
        let key = map_identity_key(receiver);
        if let Some(ic) = call
            .vm()
            .framework()
            .input
            .borrow_mut()
            .input_connections
            .get_mut(&key)
        {
            ic.batch_edit_nesting += 1;
        }
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn base_ic_end_batch_edit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let mut still_in_batch = false;
    if let Some(receiver) = call.args().and_then(|a| a.first()) {
        let key = map_identity_key(receiver);
        if let Some(ic) = call
            .vm()
            .framework()
            .input
            .borrow_mut()
            .input_connections
            .get_mut(&key)
        {
            ic.batch_edit_nesting = (ic.batch_edit_nesting - 1).max(0);
            still_in_batch = ic.batch_edit_nesting > 0;
        }
    }
    Ok(Some(DexExecutionResult::Int(i32::from(still_in_batch))))
}

fn replace_range_for_ic(
    call: &FrameworkCall<'_>,
    ic_key: &str,
    replacement: &str,
    new_cursor_position: i32,
    is_composing: bool,
) -> Result<bool> {
    let Some(mut ic) = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(ic_key)
        .cloned()
    else {
        return Ok(false);
    };
    let text = read_view_text_string(call.vm(), &ic.target_view);
    let len = text.chars().count();
    let (lo, hi) = if let (Some(cs), Some(ce)) = (ic.composing_start, ic.composing_end) {
        (cs.min(ce).min(len), cs.max(ce).min(len))
    } else {
        let (s, e) = read_view_selection(call.vm(), &ic.target_view, len);
        (s.min(e).min(len), s.max(e).min(len))
    };

    let rep_len = replacement.chars().count();
    let mut updated = String::new();
    updated.extend(text.chars().take(lo));
    updated.push_str(replacement);
    updated.extend(text.chars().skip(hi));
    let new_total = updated.chars().count();

    let next_cursor = if new_cursor_position > 0 {
        (lo + rep_len + (new_cursor_position as usize).saturating_sub(1)).min(new_total)
    } else {
        lo.saturating_sub((-new_cursor_position) as usize)
    };

    let _ = call.vm().replace_editable_text(
        &ic.target_view,
        &updated,
        next_cursor,
        lo as i32,
        (hi - lo) as i32,
        rep_len as i32,
        call.depth(),
    )?;

    if is_composing && rep_len > 0 {
        ic.composing_start = Some(lo);
        ic.composing_end = Some(lo + rep_len);
    } else {
        ic.composing_start = None;
        ic.composing_end = None;
    }
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .input_connections
        .insert(ic_key.to_owned(), ic);
    Ok(true)
}

fn base_ic_commit_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let DexValue::Int(new_cursor) = args[2] else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let text = arg_text(call, &args[1]);
    let key = map_identity_key(&args[0]);
    let ok = replace_range_for_ic(call, &key, &text, new_cursor, false)?;
    Ok(Some(DexExecutionResult::Int(i32::from(ok))))
}

fn base_ic_set_composing_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let DexValue::Int(new_cursor) = args[2] else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let text = arg_text(call, &args[1]);
    let key = map_identity_key(&args[0]);
    let ok = replace_range_for_ic(call, &key, &text, new_cursor, true)?;
    Ok(Some(DexExecutionResult::Int(i32::from(ok))))
}

fn base_ic_set_composing_region(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let (DexValue::Int(start), DexValue::Int(end)) = (&args[1], &args[2]) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(&args[0]);
    let mut input = call.vm().framework().input.borrow_mut();
    let Some(ic) = input.input_connections.get_mut(&key) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let lo = (*start).max(0) as usize;
    let hi = (*end).max(0) as usize;
    ic.composing_start = Some(lo.min(hi));
    ic.composing_end = Some(lo.max(hi));
    Ok(Some(DexExecutionResult::Int(1)))
}

fn base_ic_finish_composing_text(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    if let Some(receiver) = call.args().and_then(|a| a.first()) {
        let key = map_identity_key(receiver);
        if let Some(ic) = call
            .vm()
            .framework()
            .input
            .borrow_mut()
            .input_connections
            .get_mut(&key)
        {
            ic.composing_start = None;
            ic.composing_end = None;
        }
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn base_ic_delete_surrounding_text(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let (DexValue::Int(before), DexValue::Int(after)) = (&args[1], &args[2]) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let text = read_view_text_string(call.vm(), &target);
    let len = text.chars().count();
    let (s, e) = read_view_selection(call.vm(), &target, len);
    let lo = s.min(e).min(len);
    let hi = s.max(e).min(len);
    let del_start = lo.saturating_sub((*before).max(0) as usize);
    let del_end = (hi + (*after).max(0) as usize).min(len);

    let mut updated = String::new();
    updated.extend(text.chars().take(del_start));
    updated.extend(text.chars().skip(del_end));
    let _ = call.vm().replace_editable_text(
        &target,
        &updated,
        del_start,
        del_start as i32,
        (del_end - del_start) as i32,
        0,
        call.depth(),
    )?;
    Ok(Some(DexExecutionResult::Int(1)))
}

fn base_ic_get_text_before_cursor(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    if args.len() != 3 {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    }
    let DexValue::Int(n) = args[1] else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let text = read_view_text_string(call.vm(), &target);
    let len = text.chars().count();
    let (s, e) = read_view_selection(call.vm(), &target, len);
    let lo = s.min(e).min(len);
    let take_from = lo.saturating_sub(n.max(0) as usize);
    let slice: String = text.chars().skip(take_from).take(lo - take_from).collect();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        slice,
    )))))
}

fn base_ic_get_text_after_cursor(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    if args.len() != 3 {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    }
    let DexValue::Int(n) = args[1] else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let text = read_view_text_string(call.vm(), &target);
    let len = text.chars().count();
    let (s, e) = read_view_selection(call.vm(), &target, len);
    let hi = s.max(e).min(len);
    let slice: String = text.chars().skip(hi).take(n.max(0) as usize).collect();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        slice,
    )))))
}

fn base_ic_get_selected_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(receiver);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let text = read_view_text_string(call.vm(), &target);
    let len = text.chars().count();
    let (s, e) = read_view_selection(call.vm(), &target, len);
    let lo = s.min(e).min(len);
    let hi = s.max(e).min(len);
    if hi <= lo {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    }
    let slice: String = text.chars().skip(lo).take(hi - lo).collect();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        slice,
    )))))
}

fn base_ic_set_selection(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 3 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let (DexValue::Int(start), DexValue::Int(end)) = (&args[1], &args[2]) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let len = read_view_text_string(call.vm(), &target).chars().count();
    write_view_selection(
        call.vm(),
        &target,
        ((*start).max(0) as usize).min(len),
        ((*end).max(0) as usize).min(len),
    );
    Ok(Some(DexExecutionResult::Int(1)))
}

fn base_ic_send_key_event(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[1]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let (key_code, action) = read_key_event_data(call.vm(), &args[1])
        .map(|d| (d.key_code, d.action))
        .unwrap_or((0, 0));
    let _ = dispatch_view_key_event(call.vm(), &target, &args[1], key_code, action, call.depth())?;
    Ok(Some(DexExecutionResult::Int(1)))
}

fn base_ic_perform_editor_action(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let DexValue::Int(action_id) = args[1] else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    if let Some(target) = target {
        let _ = call
            .vm()
            .dispatch_editor_action(&target, action_id, call.depth())?;
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base TextView.java#onTextContextMenuItem
fn base_ic_perform_context_menu_action(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    const ID_SELECT_ALL: i32 = 0x0102_001f;
    const ID_CUT: i32 = 0x0102_0020;
    const ID_COPY: i32 = 0x0102_0021;
    const ID_PASTE: i32 = 0x0102_0022;

    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let DexValue::Int(id) = args[1] else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(&args[0]);
    let target = call
        .vm()
        .framework()
        .input
        .borrow()
        .input_connections
        .get(&key)
        .map(|c| c.target_view.clone());
    let Some(target) = target else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };

    let text = read_view_text_string(call.vm(), &target);
    let len = text.chars().count();
    let (s, e) = read_view_selection(call.vm(), &target, len);
    let lo = s.min(e).min(len);
    let hi = s.max(e).min(len);

    match id {
        ID_SELECT_ALL => {
            write_view_selection(call.vm(), &target, 0, len);
            Ok(Some(DexExecutionResult::Int(1)))
        }
        ID_COPY => {
            if hi > lo {
                let selected: String = text.chars().skip(lo).take(hi - lo).collect();
                clipboard::set_primary_plain_text(call.vm(), "text", selected, call.depth())?;
            }
            Ok(Some(DexExecutionResult::Int(1)))
        }
        ID_CUT => {
            if hi > lo {
                let selected: String = text.chars().skip(lo).take(hi - lo).collect();
                clipboard::set_primary_plain_text(call.vm(), "text", selected, call.depth())?;
                let mut updated = String::new();
                updated.extend(text.chars().take(lo));
                updated.extend(text.chars().skip(hi));
                write_view_text_string(call.vm(), &target, &updated);
                write_view_selection(call.vm(), &target, lo, lo);
            }
            Ok(Some(DexExecutionResult::Int(1)))
        }
        ID_PASTE => {
            if let Some(clip) = clipboard::get_primary_plain_text(call.vm()) {
                let mut updated = String::new();
                updated.extend(text.chars().take(lo));
                updated.push_str(&clip);
                updated.extend(text.chars().skip(hi));
                let next_pos = lo + clip.chars().count();
                write_view_text_string(call.vm(), &target, &updated);
                write_view_selection(call.vm(), &target, next_pos, next_pos);
            }
            Ok(Some(DexExecutionResult::Int(1)))
        }
        _ => Ok(Some(DexExecutionResult::Int(0))),
    }
}

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm().input_connection_wrapper_init(invocation);
    Ok(Some(DexExecutionResult::Void))
}

fn set_target(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm().input_connection_wrapper_set_target(invocation);
    Ok(Some(DexExecutionResult::Void))
}

fn imm_update_selection(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(args) = call.args() {
        if args.len() == 6 {
            if let (
                DexValue::Int(sel_start),
                DexValue::Int(sel_end),
                DexValue::Int(cand_start),
                DexValue::Int(cand_end),
            ) = (&args[2], &args[3], &args[4], &args[5])
            {
                let mut input = call.vm().framework().input.borrow_mut();
                input.ime.served_view = Some(args[1].clone());
                input.ime.selection_start = *sel_start;
                input.ime.selection_end = *sel_end;
                input.ime.candidates_start = *cand_start;
                input.ime.candidates_end = *cand_end;
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn imm_is_active(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let active = call
        .vm()
        .framework()
        .input
        .borrow()
        .ime
        .served_view
        .is_some()
        || call.vm().focused_view().is_some();
    Ok(Some(DexExecutionResult::Int(i32::from(active))))
}

fn imm_is_active_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(1)));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[1]) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let target_key = map_identity_key(&args[1]);
    let served = call.vm().framework().input.borrow().ime.served_view.clone();
    let active = match served {
        Some(v) => map_identity_key(&v) == target_key,
        None => call
            .vm()
            .focused_view()
            .is_none_or(|f| map_identity_key(&f) == target_key),
    };
    Ok(Some(DexExecutionResult::Int(i32::from(active))))
}

fn restart_input(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }
    let mut input = call.vm().framework().input.borrow_mut();
    input.ime.served_view = Some(args[1].clone());
    input.ime.active_connection = None;
    Ok(Some(DexExecutionResult::Void))
}

fn show_soft_input(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() < 3
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
    {
        return Ok(None);
    }
    let mut input = call.vm().framework().input.borrow_mut();
    input.ime.served_view = Some(args[1].clone());
    input.ime.soft_input_visible = true;
    Ok(Some(DexExecutionResult::Int(1)))
}

fn hide_soft_input(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .ime
        .soft_input_visible = false;
    Ok(Some(DexExecutionResult::Int(1)))
}

fn toggle_soft_input(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let mut input = call.vm().framework().input.borrow_mut();
    input.ime.soft_input_visible = !input.ime.soft_input_visible;
    Ok(Some(DexExecutionResult::Void))
}

fn cursor_anchor_builder_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
