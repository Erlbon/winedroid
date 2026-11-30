use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base ContextImpl.java#ContextImpl
// cite: frameworks-base AppOpsManager.java#AppOpsManager
// cite: frameworks-base UiModeManager.java#UiModeManager
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/app/ContextImpl;",
        superclass: Some("Landroid/content/Context;"),
        interfaces: &[],
        modifiers: 0,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/AppOpsManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AppOpsManager.java#permissionToOp
            MethodSpec {
                name: "permissionToOp",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: return_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/UiModeManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base UiModeManager.java#getCurrentModeType, getNightMode
            MethodSpec {
                name: "getCurrentModeType",
                proto: "()I",
                handler: return_one,
            },
            MethodSpec {
                name: "getNightMode",
                proto: "()I",
                handler: return_one,
            },
        ],
    },
];

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}
