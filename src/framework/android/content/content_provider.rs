use crate::dex::{DexFieldId, DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: frameworks-base ContentProvider.java#ContentProvider
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/content/ContentProvider;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base ContentProvider.java#ContentProvider
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base ContentProvider.java#attachInfo
        MethodSpec {
            name: "attachInfo",
            proto: "(Landroid/content/Context;Landroid/content/pm/ProviderInfo;)V",
            handler: attach_info,
        },
        // cite: frameworks-base ContentProvider.java#getContext
        MethodSpec {
            name: "getContext",
            proto: "()Landroid/content/Context;",
            handler: get_context,
        },
        // cite: frameworks-base ContentProvider.java#onCreate
        MethodSpec {
            name: "onCreate",
            proto: "()Z",
            handler: return_zero,
        },
        // cite: frameworks-base ContentProvider.java#shutdown
        MethodSpec {
            name: "shutdown",
            proto: "()V",
            handler: noop_void,
        },
    ],
}];

fn context_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/content/ContentProvider;".to_owned(),
        name: "mContext".to_owned(),
        type_descriptor: "Landroid/content/Context;".to_owned(),
    }
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

// cite: frameworks-base ContentProvider.java#attachInfo
fn attach_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, context, _info]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let context = context.clone();
    if call
        .read_field(&receiver, &context_field())
        .is_some_and(|existing| !matches!(existing, DexValue::Null))
    {
        return Ok(Some(DexExecutionResult::Void));
    }
    call.write_field(&receiver, &context_field(), context);

    if let Some(class_descriptor) = call.value_class_descriptor(&receiver).map(str::to_owned) {
        let method = DexMethodId {
            class_descriptor: class_descriptor.clone(),
            name: "onCreate".to_owned(),
            proto: DexProto {
                shorty: "Z".to_owned(),
                return_type: "Z".to_owned(),
                parameters: Vec::new(),
            },
        };
        if let Some(resolved) = call
            .vm()
            .resolve_exact_method_in_class_hierarchy(&class_descriptor, &method)?
        {
            match call
                .vm()
                .execute_method(None, &resolved, Some(&[receiver]), call.depth() + 1)?
            {
                DexExecutionResult::Throw(exception) => {
                    return Ok(Some(DexExecutionResult::Throw(exception)));
                }
                DexExecutionResult::Parked(execution) => {
                    return Ok(Some(DexExecutionResult::Parked(execution)));
                }
                DexExecutionResult::Int(_)
                | DexExecutionResult::Value(_)
                | DexExecutionResult::Void => {}
            }
        }
    }

    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ContentProvider.java#getContext
fn get_context(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let value = call
        .read_field(receiver, &context_field())
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}
