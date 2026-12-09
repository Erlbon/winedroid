use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base ActivityManager.java#ActivityManager, isLowRamDevice, getMemoryClass, getLargeMemoryClass
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/app/ActivityManager;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base ActivityManager.java#isLowRamDevice
        MethodSpec {
            name: "isLowRamDevice",
            proto: "()Z",
            handler: return_false,
        },
        // cite: frameworks-base ActivityManager.java#getMemoryClass
        MethodSpec {
            name: "getMemoryClass",
            proto: "()I",
            handler: memory_class,
        },
        // cite: frameworks-base ActivityManager.java#getLargeMemoryClass
        MethodSpec {
            name: "getLargeMemoryClass",
            proto: "()I",
            handler: large_memory_class,
        },
    ],
}];

fn return_false(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn memory_class(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(256)))
}

fn large_memory_class(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(512)))
}
