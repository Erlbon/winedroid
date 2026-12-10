use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base StateSet.java#StateSet, trimStateSet, stateSetMatches
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/util/StateSet;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base StateSet.java#trimStateSet
        MethodSpec {
            name: "trimStateSet",
            proto: "([II)[I",
            handler: trim_state_set,
        },
        // cite: frameworks-base StateSet.java#stateSetMatches
        MethodSpec {
            name: "stateSetMatches",
            proto: "([I[I)Z",
            handler: state_set_matches_array,
        },
        MethodSpec {
            name: "stateSetMatches",
            proto: "([II)Z",
            handler: state_set_matches_single,
        },
    ],
}];

fn read_int_array(call: &FrameworkCall<'_>, value: &DexValue) -> Option<Vec<i32>> {
    let values = call.vm().array_to_vec(value)?;
    let mut ints = Vec::with_capacity(values.len());
    for entry in values {
        match entry {
            DexValue::Int(v) => ints.push(v),
            _ => return None,
        }
    }
    Some(ints)
}

// cite: frameworks-base StateSet.java#trimStateSet
fn trim_state_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([states, DexValue::Int(new_size)]) = call.args() else {
        return Ok(None);
    };
    let Ok(new_len) = usize::try_from(*new_size) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NegativeArraySizeException;"),
        )));
    };
    let Some(elements) = call.vm().array_to_vec(states) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    };
    if elements.len() == new_len {
        return Ok(Some(DexExecutionResult::Value(states.clone())));
    }
    if new_len > elements.len() {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ArrayIndexOutOfBoundsException;"),
        )));
    }
    let trimmed = call
        .vm()
        .allocate_filled_array("[I".to_owned(), elements[..new_len].to_vec());
    Ok(Some(DexExecutionResult::Value(trimmed)))
}

// cite: frameworks-base StateSet.java#stateSetMatches
fn state_set_matches_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([spec_val, state_val]) = call.args() else {
        return Ok(None);
    };
    if matches!(spec_val, DexValue::Null | DexValue::Int(0)) {
        return Ok(Some(DexExecutionResult::Int(i32::from(matches!(
            state_val,
            DexValue::Null | DexValue::Int(0)
        )))));
    }
    let Some(state_spec) = read_int_array(call, spec_val) else {
        return Ok(None);
    };
    let state_set = if matches!(state_val, DexValue::Null | DexValue::Int(0)) {
        Vec::new()
    } else {
        let Some(values) = read_int_array(call, state_val) else {
            return Ok(None);
        };
        values
    };
    if state_set.is_empty() {
        let is_wildcard = state_spec.is_empty() || state_spec[0] == 0;
        return Ok(Some(DexExecutionResult::Int(i32::from(is_wildcard))));
    }
    for &spec_state in &state_spec {
        if spec_state == 0 {
            return Ok(Some(DexExecutionResult::Int(1)));
        }
        let (must_match, target) = if spec_state > 0 {
            (true, spec_state)
        } else {
            (false, -spec_state)
        };
        let mut found = false;
        for &state in &state_set {
            if state == 0 {
                break;
            }
            if state == target {
                if !must_match {
                    return Ok(Some(DexExecutionResult::Int(0)));
                }
                found = true;
                break;
            }
        }
        if must_match && !found {
            return Ok(Some(DexExecutionResult::Int(0)));
        }
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base StateSet.java#stateSetMatches
fn state_set_matches_single(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([spec_val, DexValue::Int(state)]) = call.args() else {
        return Ok(None);
    };
    let Some(state_spec) = read_int_array(call, spec_val) else {
        return Ok(None);
    };
    for &spec_state in &state_spec {
        if spec_state == 0 {
            return Ok(Some(DexExecutionResult::Int(1)));
        }
        if spec_state > 0 {
            if *state != spec_state {
                return Ok(Some(DexExecutionResult::Int(0)));
            }
        } else if *state == -spec_state {
            return Ok(Some(DexExecutionResult::Int(0)));
        }
    }
    Ok(Some(DexExecutionResult::Int(1)))
}
