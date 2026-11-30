use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base AnimationUtils.java#AnimationUtils
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/view/animation/AnimationUtils;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base AnimationUtils.java#currentAnimationTimeMillis
        MethodSpec {
            name: "currentAnimationTimeMillis",
            proto: "()J",
            handler: current_animation_time_millis,
        },
    ],
}];

fn current_animation_time_millis(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Long(0))))
}
