use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

use super::spanned::{
    spannable_set_span, spanned_char_at, spanned_get_span_end, spanned_get_span_flags,
    spanned_get_span_start, spanned_get_spans, spanned_length, spanned_next_span_transition,
    spanned_sub_sequence, spanned_to_string, SPANNABLE_METHODS,
};

// cite: frameworks-base SpannableStringInternal.java#SpannableStringInternal
// cite: frameworks-base SpannableString.java#SpannableString, setSpan
// cite: frameworks-base SpannableStringBuilder.java#SpannableStringBuilder, append, clear, clearSpans, replace, delete
pub(crate) const EDITABLE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "length",
        proto: "()I",
        handler: spanned_length,
    },
    MethodSpec {
        name: "charAt",
        proto: "(I)C",
        handler: spanned_char_at,
    },
    MethodSpec {
        name: "subSequence",
        proto: "(II)Ljava/lang/CharSequence;",
        handler: spanned_sub_sequence,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: spanned_to_string,
    },
    MethodSpec {
        name: "getSpans",
        proto: "(IILjava/lang/Class;)[Ljava/lang/Object;",
        handler: spanned_get_spans,
    },
    MethodSpec {
        name: "getSpanStart",
        proto: "(Ljava/lang/Object;)I",
        handler: spanned_get_span_start,
    },
    MethodSpec {
        name: "getSpanEnd",
        proto: "(Ljava/lang/Object;)I",
        handler: spanned_get_span_end,
    },
    MethodSpec {
        name: "getSpanFlags",
        proto: "(Ljava/lang/Object;)I",
        handler: spanned_get_span_flags,
    },
    MethodSpec {
        name: "nextSpanTransition",
        proto: "(IILjava/lang/Class;)I",
        handler: spanned_next_span_transition,
    },
    MethodSpec {
        name: "setSpan",
        proto: "(Ljava/lang/Object;III)V",
        handler: spannable_set_span,
    },
    MethodSpec {
        name: "append",
        proto: "(Ljava/lang/CharSequence;)Landroid/text/Editable;",
        handler: builder_append_char_sequence,
    },
    MethodSpec {
        name: "append",
        proto: "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;",
        handler: builder_append_char_sequence,
    },
    MethodSpec {
        name: "append",
        proto: "(C)Landroid/text/Editable;",
        handler: builder_append_char,
    },
    MethodSpec {
        name: "append",
        proto: "(C)Ljava/lang/Appendable;",
        handler: builder_append_char,
    },
    MethodSpec {
        name: "replace",
        proto: "(IILjava/lang/CharSequence;)Landroid/text/Editable;",
        handler: builder_replace,
    },
    MethodSpec {
        name: "delete",
        proto: "(II)Landroid/text/Editable;",
        handler: builder_delete,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: builder_clear,
    },
    MethodSpec {
        name: "clearSpans",
        proto: "()V",
        handler: builder_clear_spans,
    },
];
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/SpannableStringInternal;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SPANNABLE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/SpannableString;",
        superclass: Some("Landroid/text/SpannableStringInternal;"),
        interfaces: &[
            "Ljava/lang/CharSequence;",
            "Landroid/text/GetChars;",
            "Landroid/text/Spannable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: init_from_char_sequence,
            },
            MethodSpec {
                name: "setSpan",
                proto: "(Ljava/lang/Object;III)V",
                handler: spannable_set_span,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/SpannableStringBuilder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/lang/CharSequence;",
            "Landroid/text/GetChars;",
            "Landroid/text/Spannable;",
            "Landroid/text/Editable;",
            "Ljava/lang/Appendable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: builder_init_empty,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: builder_init_from_char_sequence,
            },
            MethodSpec {
                name: "length",
                proto: "()I",
                handler: spanned_length,
            },
            MethodSpec {
                name: "charAt",
                proto: "(I)C",
                handler: spanned_char_at,
            },
            MethodSpec {
                name: "subSequence",
                proto: "(II)Ljava/lang/CharSequence;",
                handler: spanned_sub_sequence,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: spanned_to_string,
            },
            MethodSpec {
                name: "getSpans",
                proto: "(IILjava/lang/Class;)[Ljava/lang/Object;",
                handler: spanned_get_spans,
            },
            MethodSpec {
                name: "getSpanStart",
                proto: "(Ljava/lang/Object;)I",
                handler: spanned_get_span_start,
            },
            MethodSpec {
                name: "getSpanEnd",
                proto: "(Ljava/lang/Object;)I",
                handler: spanned_get_span_end,
            },
            MethodSpec {
                name: "getSpanFlags",
                proto: "(Ljava/lang/Object;)I",
                handler: spanned_get_span_flags,
            },
            MethodSpec {
                name: "nextSpanTransition",
                proto: "(IILjava/lang/Class;)I",
                handler: spanned_next_span_transition,
            },
            MethodSpec {
                name: "setSpan",
                proto: "(Ljava/lang/Object;III)V",
                handler: spannable_set_span,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;)Landroid/text/SpannableStringBuilder;",
                handler: builder_append_char_sequence,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;)Landroid/text/Editable;",
                handler: builder_append_char_sequence,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;",
                handler: builder_append_char_sequence,
            },
            MethodSpec {
                name: "append",
                proto: "(C)Landroid/text/SpannableStringBuilder;",
                handler: builder_append_char,
            },
            MethodSpec {
                name: "append",
                proto: "(C)Landroid/text/Editable;",
                handler: builder_append_char,
            },
            MethodSpec {
                name: "append",
                proto: "(C)Ljava/lang/Appendable;",
                handler: builder_append_char,
            },
            MethodSpec {
                name: "replace",
                proto: "(IILjava/lang/CharSequence;)Landroid/text/SpannableStringBuilder;",
                handler: builder_replace,
            },
            MethodSpec {
                name: "replace",
                proto: "(IILjava/lang/CharSequence;)Landroid/text/Editable;",
                handler: builder_replace,
            },
            MethodSpec {
                name: "delete",
                proto: "(II)Landroid/text/SpannableStringBuilder;",
                handler: builder_delete,
            },
            MethodSpec {
                name: "delete",
                proto: "(II)Landroid/text/Editable;",
                handler: builder_delete,
            },
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: builder_clear,
            },
            MethodSpec {
                name: "clearSpans",
                proto: "()V",
                handler: builder_clear_spans,
            },
        ],
    },
];

// cite: frameworks-base SpannableStringBuilder.java#SpannableStringBuilder
fn builder_init_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.text_mut().string_values.insert(key, String::new());
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SpannableStringBuilder.java#SpannableStringBuilder
fn builder_init_from_char_sequence(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, text_arg]) = call.args() else {
        return Ok(None);
    };
    if matches!(text_arg, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let text = call.char_sequence_text(text_arg).unwrap_or_default();
    let key = call.value_identity_key(receiver);
    call.text_mut().string_values.insert(key, text);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SpannableStringBuilder.java#append
fn builder_append_char_sequence(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, text_arg]) = call.args() else {
        return Ok(None);
    };
    if matches!(text_arg, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let receiver = receiver.clone();
    let suffix = call.char_sequence_text(text_arg).unwrap_or_default();
    let key = call.value_identity_key(&receiver);
    call.text_mut()
        .string_values
        .entry(key)
        .or_default()
        .push_str(&suffix);
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: frameworks-base SpannableStringBuilder.java#append
fn builder_append_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(code_unit)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let key = call.value_identity_key(&receiver);
    if let Some(ch) = char::from_u32(*code_unit as u32) {
        call.text_mut()
            .string_values
            .entry(key)
            .or_default()
            .push(ch);
    }
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: frameworks-base SpannableStringBuilder.java#replace
fn builder_replace(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(start), DexValue::Int(end), text_arg]) = call.args() else {
        return Ok(None);
    };
    if matches!(text_arg, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let receiver = receiver.clone();
    let start = *start;
    let end = *end;
    let replacement = call.char_sequence_text(text_arg).unwrap_or_default();
    let key = call.value_identity_key(&receiver);
    let mut text_state = call.text_mut();
    let current = text_state.string_values.entry(key).or_default();
    let units: Vec<u16> = current.encode_utf16().collect();
    if start < 0 || end < start || (end as usize) > units.len() {
        drop(text_state);
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IndexOutOfBoundsException;"),
        )));
    }
    let mut next_units = Vec::with_capacity(units.len());
    next_units.extend_from_slice(&units[..start as usize]);
    next_units.extend(replacement.encode_utf16());
    next_units.extend_from_slice(&units[end as usize..]);
    *current = String::from_utf16_lossy(&next_units);
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: frameworks-base SpannableStringBuilder.java#delete
fn builder_delete(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(start), DexValue::Int(end)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let start = *start;
    let end = *end;
    let key = call.value_identity_key(&receiver);
    let mut text_state = call.text_mut();
    let current = text_state.string_values.entry(key).or_default();
    let units: Vec<u16> = current.encode_utf16().collect();
    if start < 0 || end < start || (end as usize) > units.len() {
        drop(text_state);
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IndexOutOfBoundsException;"),
        )));
    }
    let mut next_units = Vec::with_capacity(units.len() - (end - start) as usize);
    next_units.extend_from_slice(&units[..start as usize]);
    next_units.extend_from_slice(&units[end as usize..]);
    *current = String::from_utf16_lossy(&next_units);
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: frameworks-base SpannableStringBuilder.java#clear
fn builder_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut text_state = call.text_mut();
    text_state.string_values.insert(key.clone(), String::new());
    text_state.spannable_spans.remove(&key);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SpannableStringBuilder.java#clearSpans
fn builder_clear_spans(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.text_mut().spannable_spans.remove(&key);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SpannableString.java#SpannableString
fn init_from_char_sequence(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    if call.value_class_descriptor(&args[0]) != Some("Landroid/text/SpannableString;") {
        return Ok(None);
    }
    let Some(text) = call.char_sequence_text(&args[1]) else {
        return Ok(None);
    };
    let key = call.value_identity_key(&args[0]);
    call.text_mut().string_values.insert(key, text);
    Ok(Some(DexExecutionResult::Void))
}
