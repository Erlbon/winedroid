use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base VelocityTracker.java#VelocityTracker, obtain, recycle, clear, addMovement, computeCurrentVelocity, getXVelocity, getYVelocity
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/view/VelocityTracker;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "obtain",
            proto: "()Landroid/view/VelocityTracker;",
            handler: obtain,
        },
        MethodSpec {
            name: "recycle",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "clear",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "addMovement",
            proto: "(Landroid/view/MotionEvent;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "computeCurrentVelocity",
            proto: "(I)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "computeCurrentVelocity",
            proto: "(IF)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "getXVelocity",
            proto: "()F",
            handler: return_zero_float,
        },
        MethodSpec {
            name: "getYVelocity",
            proto: "()F",
            handler: return_zero_float,
        },
    ],
}];

fn obtain(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.vm().allocate_object(
        "Landroid/view/VelocityTracker;".to_owned(),
    ))))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero_float(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        crate::dex_interpreter::DexValue::Float(0.0),
    )))
}
