use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: frameworks-base ContentResolver.java#ContentResolver
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/content/ContentResolver;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base ContentResolver.java#registerContentObserver
        MethodSpec {
            name: "registerContentObserver",
            proto: "(Landroid/net/Uri;ZLandroid/database/ContentObserver;)V",
            handler: register_content_observer,
        },
        // cite: frameworks-base ContentResolver.java#unregisterContentObserver
        MethodSpec {
            name: "unregisterContentObserver",
            proto: "(Landroid/database/ContentObserver;)V",
            handler: unregister_content_observer,
        },
    ],
}];

fn register_content_observer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    if !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !call.value_is_object_like(&args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn unregister_content_observer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    if !call.value_is_object_like(&args[0]) || !call.value_is_object_like(&args[1]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
