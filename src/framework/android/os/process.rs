use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Process.java#Process
// cite: frameworks-base StrictMode.java#StrictMode
// cite: frameworks-base Trace.java#Trace
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/os/Process;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Process.java#myPid
            MethodSpec {
                name: "myPid",
                proto: "()I",
                handler: my_pid,
            },
            // cite: frameworks-base Process.java#myUid
            MethodSpec {
                name: "myUid",
                proto: "()I",
                handler: my_uid,
            },
            // cite: frameworks-base Process.java#setThreadPriority
            MethodSpec {
                name: "setThreadPriority",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setThreadPriority",
                proto: "(II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/StrictMode;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base StrictMode.java#getVmPolicy
            MethodSpec {
                name: "getVmPolicy",
                proto: "()Landroid/os/StrictMode$VmPolicy;",
                handler: get_vm_policy,
            },
            // cite: frameworks-base StrictMode.java#setVmPolicy
            MethodSpec {
                name: "setVmPolicy",
                proto: "(Landroid/os/StrictMode$VmPolicy;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/Trace;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Trace.java#beginSection
            MethodSpec {
                name: "beginSection",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            // cite: frameworks-base Trace.java#endSection
            MethodSpec {
                name: "endSection",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Trace.java#setCounter
            MethodSpec {
                name: "setCounter",
                proto: "(Ljava/lang/String;J)V",
                handler: noop_void,
            },
            // cite: frameworks-base Trace.java#isEnabled
            MethodSpec {
                name: "isEnabled",
                proto: "()Z",
                handler: return_zero,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn my_pid(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1000)))
}

fn my_uid(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(10000)))
}

fn get_vm_policy(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/StrictMode$VmPolicy;:default"),
    ))))
}
