use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

use super::spanned::spannable_set_span;

// cite: frameworks-base SpannableStringInternal.java#SpannableStringInternal
// cite: frameworks-base SpannableString.java#SpannableString, setSpan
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
        methods: &[MethodSpec {
            name: "setSpan",
            proto: "(Ljava/lang/Object;III)V",
            handler: spannable_set_span,
        }],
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
];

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
