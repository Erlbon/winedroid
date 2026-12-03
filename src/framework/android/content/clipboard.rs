use std::rc::Rc;

use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::helpers::{
    dex_value_is_object_like, map_identity_key, value_class_descriptor,
};
use crate::framework::state::ClipDataRecord;
use crate::framework::vm::FrameworkVm;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base ClipboardManager.java#ClipboardManager, OnPrimaryClipChangedListener
// cite: frameworks-base ClipData.java#ClipData, Item
// cite: frameworks-base ClipDescription.java#ClipDescription, MIMETYPE_TEXT_PLAIN
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/ClipboardManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ClipboardManager.java#getText, setText, hasText
            MethodSpec {
                name: "getText",
                proto: "()Ljava/lang/CharSequence;",
                handler: clipboard_get_text,
            },
            MethodSpec {
                name: "setText",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: clipboard_set_text,
            },
            MethodSpec {
                name: "hasText",
                proto: "()Z",
                handler: clipboard_has_text,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ClipboardManager;",
        superclass: Some("Landroid/text/ClipboardManager;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ClipboardManager.java#setPrimaryClip, getPrimaryClip, hasPrimaryClip, clearPrimaryClip, getPrimaryClipDescription, getText, setText, hasText, addPrimaryClipChangedListener, removePrimaryClipChangedListener
            MethodSpec {
                name: "setPrimaryClip",
                proto: "(Landroid/content/ClipData;)V",
                handler: clipboard_set_primary_clip,
            },
            MethodSpec {
                name: "getPrimaryClip",
                proto: "()Landroid/content/ClipData;",
                handler: clipboard_get_primary_clip,
            },
            MethodSpec {
                name: "hasPrimaryClip",
                proto: "()Z",
                handler: clipboard_has_primary_clip,
            },
            MethodSpec {
                name: "clearPrimaryClip",
                proto: "()V",
                handler: clipboard_clear_primary_clip,
            },
            MethodSpec {
                name: "getPrimaryClipDescription",
                proto: "()Landroid/content/ClipDescription;",
                handler: clipboard_get_primary_clip_description,
            },
            MethodSpec {
                name: "getText",
                proto: "()Ljava/lang/CharSequence;",
                handler: clipboard_get_text,
            },
            MethodSpec {
                name: "setText",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: clipboard_set_text,
            },
            MethodSpec {
                name: "hasText",
                proto: "()Z",
                handler: clipboard_has_text,
            },
            MethodSpec {
                name: "addPrimaryClipChangedListener",
                proto: "(Landroid/content/ClipboardManager$OnPrimaryClipChangedListener;)V",
                handler: clipboard_add_listener,
            },
            MethodSpec {
                name: "removePrimaryClipChangedListener",
                proto: "(Landroid/content/ClipboardManager$OnPrimaryClipChangedListener;)V",
                handler: clipboard_remove_listener,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ClipboardManager$OnPrimaryClipChangedListener;",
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
        descriptor: "Landroid/content/ClipData;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ClipData.java#newPlainText, getItemCount, getItemAt, getDescription, addItem
            MethodSpec {
                name: "newPlainText",
                proto:
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                handler: clip_data_new_plain_text,
            },
            MethodSpec {
                name: "getItemCount",
                proto: "()I",
                handler: clip_data_get_item_count,
            },
            MethodSpec {
                name: "getItemAt",
                proto: "(I)Landroid/content/ClipData$Item;",
                handler: clip_data_get_item_at,
            },
            MethodSpec {
                name: "getDescription",
                proto: "()Landroid/content/ClipDescription;",
                handler: clip_data_get_description,
            },
            MethodSpec {
                name: "addItem",
                proto: "(Landroid/content/ClipData$Item;)V",
                handler: clip_data_add_item,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ClipData$Item;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ClipData.java#Item, getText, coerceToText
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: clip_item_init,
            },
            MethodSpec {
                name: "getText",
                proto: "()Ljava/lang/CharSequence;",
                handler: clip_item_get_text,
            },
            MethodSpec {
                name: "coerceToText",
                proto: "(Landroid/content/Context;)Ljava/lang/CharSequence;",
                handler: clip_item_get_text,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ClipDescription;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base ClipDescription.java#MIMETYPE_TEXT_PLAIN
            StaticFieldSpec {
                name: "MIMETYPE_TEXT_PLAIN",
                type_descriptor: "Ljava/lang/String;",
                value: StaticFieldValue::Str("text/plain"),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ClipDescription.java#getLabel, hasMimeType, getMimeTypeCount, getMimeType
            MethodSpec {
                name: "getLabel",
                proto: "()Ljava/lang/CharSequence;",
                handler: clip_desc_get_label,
            },
            MethodSpec {
                name: "hasMimeType",
                proto: "(Ljava/lang/String;)Z",
                handler: clip_desc_has_mime_type,
            },
            MethodSpec {
                name: "getMimeTypeCount",
                proto: "()I",
                handler: clip_desc_get_mime_type_count,
            },
            MethodSpec {
                name: "getMimeType",
                proto: "(I)Ljava/lang/String;",
                handler: clip_desc_get_mime_type,
            },
        ],
    },
];

fn value_as_string(vm: &dyn FrameworkVm, value: &DexValue) -> String {
    match value {
        DexValue::String(s) => s.to_string(),
        _ => {
            let key = map_identity_key(value);
            vm.framework()
                .text
                .borrow()
                .string_values
                .get(&key)
                .cloned()
                .unwrap_or_default()
        }
    }
}

fn host_clipboard_enabled() -> bool {
    !cfg!(test)
        && std::env::var_os("WINEDROID_HEADLESS").is_none()
        && std::env::var_os("WINEDROID_AUTOMATION_SCRIPT").is_none()
}

fn write_host_clipboard(text: &str) {
    if !host_clipboard_enabled() {
        return;
    }
    #[cfg(target_os = "macos")]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};
        if let Ok(mut child) = Command::new("/usr/bin/pbcopy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = text;
}

fn read_host_clipboard() -> Option<String> {
    if !host_clipboard_enabled() {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("/usr/bin/pbpaste").output().ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8(output.stdout).ok()
    }
    #[cfg(not(target_os = "macos"))]
    None
}

fn notify_clip_listeners(vm: &dyn FrameworkVm, depth: usize) -> Result<()> {
    let listeners = vm.framework().input.borrow().clipboard.listeners.clone();
    for listener in listeners {
        if !dex_value_is_object_like(&listener) {
            continue;
        }
        let Some(desc) = value_class_descriptor(&listener) else {
            continue;
        };
        let method = DexMethodId {
            class_descriptor: desc.to_owned(),
            name: "onPrimaryClipChanged".to_owned(),
            proto: DexProto {
                shorty: "V".to_owned(),
                return_type: "V".to_owned(),
                parameters: Vec::new(),
            },
        };
        if let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(desc, &method)? {
            let _ = vm.execute_method(None, &resolved, Some(&[listener]), depth + 1)?;
        }
    }
    Ok(())
}

pub(crate) fn set_primary_plain_text(
    vm: &dyn FrameworkVm,
    label: &str,
    text: String,
    depth: usize,
) -> Result<()> {
    write_host_clipboard(&text);
    vm.framework().input.borrow_mut().clipboard.primary_clip = Some(ClipDataRecord {
        label: label.to_owned(),
        mime_types: vec!["text/plain".to_owned()],
        items: vec![text],
    });
    notify_clip_listeners(vm, depth)
}

pub(crate) fn get_primary_plain_text(vm: &dyn FrameworkVm) -> Option<String> {
    if let Some(host_text) = read_host_clipboard() {
        if !host_text.is_empty() {
            return Some(host_text);
        }
    }
    vm.framework()
        .input
        .borrow()
        .clipboard
        .primary_clip
        .as_ref()
        .and_then(|c| c.items.first().cloned())
}

fn allocate_clip_data(vm: &dyn FrameworkVm, record: ClipDataRecord) -> DexValue {
    let obj = vm.allocate_object("Landroid/content/ClipData;".to_owned());
    let key = map_identity_key(&obj);
    vm.framework()
        .input
        .borrow_mut()
        .clipboard
        .clips
        .insert(key, record);
    obj
}

fn allocate_clip_description(
    vm: &dyn FrameworkVm,
    label: String,
    mime_types: Vec<String>,
) -> DexValue {
    let obj = vm.allocate_object("Landroid/content/ClipDescription;".to_owned());
    let key = map_identity_key(&obj);
    vm.framework()
        .input
        .borrow_mut()
        .clipboard
        .clip_descriptions
        .insert(key, (label, mime_types));
    obj
}

fn clipboard_set_primary_clip(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Void));
    }
    let clip_key = map_identity_key(&args[1]);
    let record = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clips
        .get(&clip_key)
        .cloned();
    if let Some(rec) = record {
        if let Some(first) = rec.items.first() {
            write_host_clipboard(first);
        }
        call.vm()
            .framework()
            .input
            .borrow_mut()
            .clipboard
            .primary_clip = Some(rec);
        notify_clip_listeners(call.vm(), call.depth())?;
    }
    Ok(Some(DexExecutionResult::Void))
}

fn clipboard_get_primary_clip(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let record = {
        let existing = call
            .vm()
            .framework()
            .input
            .borrow()
            .clipboard
            .primary_clip
            .clone();
        if existing.is_some() {
            existing
        } else {
            read_host_clipboard()
                .filter(|t| !t.is_empty())
                .map(|t| ClipDataRecord {
                    label: "host".to_owned(),
                    mime_types: vec!["text/plain".to_owned()],
                    items: vec![t],
                })
        }
    };
    let val = match record {
        Some(rec) => allocate_clip_data(call.vm(), rec),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}

fn clipboard_has_primary_clip(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let has = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .primary_clip
        .is_some()
        || read_host_clipboard().is_some_and(|t| !t.is_empty());
    Ok(Some(DexExecutionResult::Int(i32::from(has))))
}

fn clipboard_clear_primary_clip(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .clipboard
        .primary_clip = None;
    notify_clip_listeners(call.vm(), call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn clipboard_get_primary_clip_description(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let desc = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .primary_clip
        .as_ref()
        .map(|c| (c.label.clone(), c.mime_types.clone()));
    let val = match desc {
        Some((label, mimes)) => allocate_clip_description(call.vm(), label, mimes),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}

fn clipboard_get_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let val = match get_primary_plain_text(call.vm()) {
        Some(text) => DexValue::String(Rc::from(text)),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}

fn clipboard_set_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Void));
    }
    let text = value_as_string(call.vm(), &args[1]);
    set_primary_plain_text(call.vm(), "text", text, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn clipboard_has_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let has = get_primary_plain_text(call.vm()).is_some_and(|t| !t.is_empty());
    Ok(Some(DexExecutionResult::Int(i32::from(has))))
}

fn clipboard_add_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[1]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = map_identity_key(&args[1]);
    let mut input = call.vm().framework().input.borrow_mut();
    if !input
        .clipboard
        .listeners
        .iter()
        .any(|l| map_identity_key(l) == key)
    {
        input.clipboard.listeners.push(args[1].clone());
    }
    Ok(Some(DexExecutionResult::Void))
}

fn clipboard_remove_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 || !call.value_is_object_like(&args[1]) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = map_identity_key(&args[1]);
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .clipboard
        .listeners
        .retain(|l| map_identity_key(l) != key);
    Ok(Some(DexExecutionResult::Void))
}

fn clip_data_new_plain_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let label = value_as_string(call.vm(), &args[0]);
    let text = value_as_string(call.vm(), &args[1]);
    let obj = allocate_clip_data(
        call.vm(),
        ClipDataRecord {
            label,
            mime_types: vec!["text/plain".to_owned()],
            items: vec![text],
        },
    );
    Ok(Some(DexExecutionResult::Value(obj)))
}

fn clip_data_get_item_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(receiver);
    let count = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clips
        .get(&key)
        .map(|c| c.items.len() as i32)
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(count)))
}

fn clip_data_get_item_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    }
    let DexValue::Int(idx) = args[1] else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(&args[0]);
    let text = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clips
        .get(&key)
        .and_then(|c| c.items.get(idx as usize).cloned());
    let Some(text) = text else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let item = call
        .vm()
        .allocate_object("Landroid/content/ClipData$Item;".to_owned());
    let item_key = map_identity_key(&item);
    call.vm()
        .framework()
        .input
        .borrow_mut()
        .clipboard
        .clip_items
        .insert(item_key, text);
    Ok(Some(DexExecutionResult::Value(item)))
}

fn clip_data_get_description(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(receiver);
    let pair = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clips
        .get(&key)
        .map(|c| (c.label.clone(), c.mime_types.clone()));
    let val = match pair {
        Some((label, mimes)) => allocate_clip_description(call.vm(), label, mimes),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}

fn clip_data_add_item(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Void));
    }
    let clip_key = map_identity_key(&args[0]);
    let item_key = map_identity_key(&args[1]);
    let mut input = call.vm().framework().input.borrow_mut();
    let text = input
        .clipboard
        .clip_items
        .get(&item_key)
        .cloned()
        .unwrap_or_default();
    if let Some(clip) = input.clipboard.clips.get_mut(&clip_key) {
        clip.items.push(text);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn clip_item_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if args.len() == 2 && call.value_is_object_like(&args[0]) {
        let text = value_as_string(call.vm(), &args[1]);
        let key = map_identity_key(&args[0]);
        call.vm()
            .framework()
            .input
            .borrow_mut()
            .clipboard
            .clip_items
            .insert(key, text);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn clip_item_get_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(receiver);
    let val = match call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clip_items
        .get(&key)
        .cloned()
    {
        Some(text) => DexValue::String(Rc::from(text)),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}

fn clip_desc_get_label(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(receiver);
    let label = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clip_descriptions
        .get(&key)
        .map(|(l, _)| l.clone());
    let val = match label {
        Some(s) => DexValue::String(Rc::from(s)),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}

fn clip_desc_has_mime_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let key = map_identity_key(&args[0]);
    let needle = value_as_string(call.vm(), &args[1]);
    let matched = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clip_descriptions
        .get(&key)
        .is_some_and(|(_, mimes)| mimes.iter().any(|m| m == &needle || m == "*/*"));
    Ok(Some(DexExecutionResult::Int(i32::from(matched))))
}

fn clip_desc_get_mime_type_count(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|a| a.first()) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let key = map_identity_key(receiver);
    let count = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clip_descriptions
        .get(&key)
        .map(|(_, m)| m.len() as i32)
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(count)))
}

fn clip_desc_get_mime_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    if args.len() != 2 {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    }
    let DexValue::Int(idx) = args[1] else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let key = map_identity_key(&args[0]);
    let mime = call
        .vm()
        .framework()
        .input
        .borrow()
        .clipboard
        .clip_descriptions
        .get(&key)
        .and_then(|(_, m)| m.get(idx as usize).cloned());
    let val = match mime {
        Some(s) => DexValue::String(Rc::from(s)),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(val)))
}
