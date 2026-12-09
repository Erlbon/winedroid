use std::rc::Rc;

use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::FragmentOp;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Fragment.java#Fragment
// cite: frameworks-base FragmentManager.java#FragmentManager, OnBackStackChangedListener, POP_BACK_STACK_INCLUSIVE
// cite: frameworks-base FragmentTransaction.java#FragmentTransaction
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/app/Fragment;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Fragment.java#Fragment
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Fragment.java#getActivity, getContext
            MethodSpec {
                name: "getActivity",
                proto: "()Landroid/app/Activity;",
                handler: fragment_get_activity,
            },
            MethodSpec {
                name: "getContext",
                proto: "()Landroid/content/Context;",
                handler: fragment_get_activity,
            },
            // cite: frameworks-base Fragment.java#onAttach, onCreate, onCreateView, onViewCreated, onActivityCreated, onViewStateRestored, onStart, onResume, onSaveInstanceState, onPause, onStop, onDestroyView, onDestroy, onDetach
            MethodSpec {
                name: "onAttach",
                proto: "(Landroid/content/Context;)V",
                handler: fragment_on_attach_context,
            },
            MethodSpec {
                name: "onAttach",
                proto: "(Landroid/app/Activity;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onCreate",
                proto: "(Landroid/os/Bundle;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onCreateView",
                proto: "(Landroid/view/LayoutInflater;Landroid/view/ViewGroup;Landroid/os/Bundle;)Landroid/view/View;",
                handler: return_null,
            },
            MethodSpec {
                name: "onViewCreated",
                proto: "(Landroid/view/View;Landroid/os/Bundle;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onActivityCreated",
                proto: "(Landroid/os/Bundle;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onViewStateRestored",
                proto: "(Landroid/os/Bundle;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onStart",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onResume",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onSaveInstanceState",
                proto: "(Landroid/os/Bundle;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onPause",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onStop",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDestroyView",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDestroy",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDetach",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/FragmentManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base FragmentManager.java#POP_BACK_STACK_INCLUSIVE
            StaticFieldSpec {
                name: "POP_BACK_STACK_INCLUSIVE",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base FragmentManager.java#findFragmentByTag, findFragmentById
            MethodSpec {
                name: "findFragmentByTag",
                proto: "(Ljava/lang/String;)Landroid/app/Fragment;",
                handler: find_fragment_by_tag,
            },
            MethodSpec {
                name: "findFragmentById",
                proto: "(I)Landroid/app/Fragment;",
                handler: find_fragment_by_id,
            },
            // cite: frameworks-base FragmentManager.java#beginTransaction
            MethodSpec {
                name: "beginTransaction",
                proto: "()Landroid/app/FragmentTransaction;",
                handler: begin_transaction,
            },
            // cite: frameworks-base FragmentManager.java#executePendingTransactions
            MethodSpec {
                name: "executePendingTransactions",
                proto: "()Z",
                handler: fm_execute_pending_transactions,
            },
            // cite: frameworks-base FragmentManager.java#popBackStack, popBackStackImmediate, getBackStackEntryCount, addOnBackStackChangedListener, removeOnBackStackChangedListener
            MethodSpec {
                name: "popBackStack",
                proto: "()V",
                handler: fm_pop_back_stack_void,
            },
            MethodSpec {
                name: "popBackStack",
                proto: "(Ljava/lang/String;I)V",
                handler: fm_pop_back_stack_name_void,
            },
            MethodSpec {
                name: "popBackStack",
                proto: "(II)V",
                handler: fm_pop_back_stack_id_void,
            },
            MethodSpec {
                name: "popBackStackImmediate",
                proto: "()Z",
                handler: fm_pop_back_stack_immediate,
            },
            MethodSpec {
                name: "popBackStackImmediate",
                proto: "(Ljava/lang/String;I)Z",
                handler: fm_pop_back_stack_name_immediate,
            },
            MethodSpec {
                name: "popBackStackImmediate",
                proto: "(II)Z",
                handler: fm_pop_back_stack_id_immediate,
            },
            MethodSpec {
                name: "getBackStackEntryCount",
                proto: "()I",
                handler: fm_get_back_stack_entry_count,
            },
            MethodSpec {
                name: "addOnBackStackChangedListener",
                proto: "(Landroid/app/FragmentManager$OnBackStackChangedListener;)V",
                handler: fm_add_back_stack_listener,
            },
            MethodSpec {
                name: "removeOnBackStackChangedListener",
                proto: "(Landroid/app/FragmentManager$OnBackStackChangedListener;)V",
                handler: fm_remove_back_stack_listener,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/FragmentManager$OnBackStackChangedListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/FragmentTransaction;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base FragmentTransaction.java#add
            MethodSpec {
                name: "add",
                proto:
                    "(Landroid/app/Fragment;Ljava/lang/String;)Landroid/app/FragmentTransaction;",
                handler: transaction_add_tag,
            },
            MethodSpec {
                name: "add",
                proto: "(ILandroid/app/Fragment;)Landroid/app/FragmentTransaction;",
                handler: transaction_add_container,
            },
            MethodSpec {
                name: "add",
                proto:
                    "(ILandroid/app/Fragment;Ljava/lang/String;)Landroid/app/FragmentTransaction;",
                handler: transaction_add_container,
            },
            // cite: frameworks-base FragmentTransaction.java#replace
            MethodSpec {
                name: "replace",
                proto: "(ILandroid/app/Fragment;)Landroid/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            MethodSpec {
                name: "replace",
                proto:
                    "(ILandroid/app/Fragment;Ljava/lang/String;)Landroid/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            // cite: frameworks-base FragmentTransaction.java#remove
            MethodSpec {
                name: "remove",
                proto: "(Landroid/app/Fragment;)Landroid/app/FragmentTransaction;",
                handler: transaction_remove,
            },
            // cite: frameworks-base FragmentTransaction.java#addToBackStack
            MethodSpec {
                name: "addToBackStack",
                proto: "(Ljava/lang/String;)Landroid/app/FragmentTransaction;",
                handler: transaction_add_to_back_stack,
            },
            // cite: frameworks-base FragmentTransaction.java#commit, commitAllowingStateLoss, commitNow, commitNowAllowingStateLoss
            MethodSpec {
                name: "commit",
                proto: "()I",
                handler: transaction_commit,
            },
            MethodSpec {
                name: "commitAllowingStateLoss",
                proto: "()I",
                handler: transaction_commit,
            },
            MethodSpec {
                name: "commitNow",
                proto: "()V",
                handler: transaction_commit_now,
            },
            MethodSpec {
                name: "commitNowAllowingStateLoss",
                proto: "()V",
                handler: transaction_commit_now,
            },
        ],
    },
];

pub(crate) fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base Fragment.java#onAttach
pub(crate) fn fragment_on_attach_context(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(fragment) = call.arg(0).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let Some(activity) = call.vm().active_activity_receiver() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let Some(class_descriptor) = call.value_class_descriptor(&fragment).map(str::to_owned) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let method = DexMethodId {
        class_descriptor: class_descriptor.clone(),
        name: "onAttach".to_owned(),
        proto: DexProto {
            shorty: "VL".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec!["Landroid/app/Activity;".to_owned()],
        },
    };
    if let Some(resolved) = call
        .vm()
        .resolve_exact_method_in_class_hierarchy(&class_descriptor, &method)?
    {
        if resolved.class_descriptor != "Landroid/app/Fragment;" {
            let result = call.vm().execute_method(
                None,
                &resolved,
                Some(&[fragment, activity]),
                call.depth() + 1,
            )?;
            return Ok(Some(result));
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn fragment_get_activity(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .vm()
        .active_activity_receiver()
        .map(DexExecutionResult::Value))
}

fn begin_transaction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let tx = call
        .vm()
        .begin_fragment_transaction(call.arg(0), "Landroid/app/FragmentTransaction;");
    Ok(Some(DexExecutionResult::Value(tx)))
}

pub(crate) fn fm_execute_pending_transactions(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let executed = call
        .vm()
        .exec_pending_fragment_transactions(call.arg(0), call.depth())?;
    Ok(Some(DexExecutionResult::Int(i32::from(executed))))
}

pub(crate) fn find_fragment_by_tag(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let tag = match call.args().and_then(|a| a.get(1)) {
        Some(DexValue::String(s)) => s.as_ref(),
        _ => return Ok(Some(DexExecutionResult::Value(DexValue::Null))),
    };
    let found = call.vm().find_managed_fragment_by_tag(call.arg(0), tag);
    Ok(Some(DexExecutionResult::Value(found)))
}

pub(crate) fn find_fragment_by_id(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let id = match call.args().and_then(|a| a.get(1)) {
        Some(DexValue::Int(id)) => *id,
        _ => return Ok(Some(DexExecutionResult::Value(DexValue::Null))),
    };
    let found = call.vm().find_managed_fragment_by_id(call.arg(0), id);
    Ok(Some(DexExecutionResult::Value(found)))
}

pub(crate) fn transaction_add_tag(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    if let Some(args) = call.args() {
        if let (Some(tx), Some(fragment)) = (args.first(), args.get(1)) {
            if matches!(fragment, DexValue::Object(_) | DexValue::Reference(_)) {
                let tag = match args.get(2) {
                    Some(DexValue::String(s)) => Some(s.to_string()),
                    _ => None,
                };
                call.vm().record_fragment_transaction_op(
                    tx,
                    FragmentOp::Add {
                        container_id: None,
                        fragment: fragment.clone(),
                        tag,
                    },
                );
            }
        }
        return Ok(args.first().cloned().map(DexExecutionResult::Value));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/app/FragmentTransaction;"),
    ))))
}

pub(crate) fn transaction_add_container(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let container_id = match args.get(1) {
        Some(DexValue::Int(-1)) => {
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalArgumentException;"),
            )));
        }
        Some(DexValue::Int(0)) => None,
        Some(DexValue::Int(id)) => Some(*id),
        _ => None,
    };
    if let (Some(tx), Some(fragment)) = (args.first(), args.get(2)) {
        if matches!(fragment, DexValue::Object(_) | DexValue::Reference(_)) {
            let tag = match args.get(3) {
                Some(DexValue::String(s)) => Some(s.to_string()),
                _ => None,
            };
            call.vm().record_fragment_transaction_op(
                tx,
                FragmentOp::Add {
                    container_id,
                    fragment: fragment.clone(),
                    tag,
                },
            );
        }
    }
    Ok(args.first().cloned().map(DexExecutionResult::Value))
}

pub(crate) fn transaction_replace(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let container_id = match args.get(1) {
        Some(DexValue::Int(0 | -1)) => {
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalArgumentException;"),
            )));
        }
        Some(DexValue::Int(id)) => Some(*id),
        _ => None,
    };
    if let (Some(tx), Some(fragment)) = (args.first(), args.get(2)) {
        if matches!(fragment, DexValue::Object(_) | DexValue::Reference(_)) {
            let tag = match args.get(3) {
                Some(DexValue::String(s)) => Some(s.to_string()),
                _ => None,
            };
            call.vm().record_fragment_transaction_op(
                tx,
                FragmentOp::Replace {
                    container_id,
                    fragment: fragment.clone(),
                    tag,
                },
            );
        }
    }
    Ok(args.first().cloned().map(DexExecutionResult::Value))
}

pub(crate) fn transaction_remove(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if let (Some(tx), Some(fragment)) = (args.first(), args.get(1)) {
        if matches!(fragment, DexValue::Object(_) | DexValue::Reference(_)) {
            call.vm().record_fragment_transaction_op(
                tx,
                FragmentOp::Remove {
                    fragment: fragment.clone(),
                },
            );
        }
    }
    Ok(args.first().cloned().map(DexExecutionResult::Value))
}

pub(crate) fn transaction_add_to_back_stack(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let name = match args.get(1) {
        Some(DexValue::String(s)) => Some(s.to_string()),
        _ => None,
    };
    if let Some(tx) = args.first() {
        call.vm().set_fragment_transaction_back_stack(tx, name);
    }
    Ok(args.first().cloned().map(DexExecutionResult::Value))
}

pub(crate) fn transaction_commit(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    match call
        .vm()
        .commit_fragment_transaction(call.arg(0), false, call.depth())?
    {
        Ok(id) => Ok(Some(DexExecutionResult::Int(id))),
        Err(ex_desc) => Ok(Some(DexExecutionResult::Throw(call.alloc_object(ex_desc)))),
    }
}

pub(crate) fn transaction_commit_now(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    match call
        .vm()
        .commit_fragment_transaction(call.arg(0), true, call.depth())?
    {
        Ok(_) => Ok(Some(DexExecutionResult::Void)),
        Err(ex_desc) => Ok(Some(DexExecutionResult::Throw(call.alloc_object(ex_desc)))),
    }
}

pub(crate) fn fm_pop_back_stack_void(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    call.vm()
        .enqueue_pop_fragment_back_stack(call.arg(0), None, None, 0);
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn fm_pop_back_stack_name_void(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let name = match call.args().and_then(|a| a.get(1)) {
        Some(DexValue::String(s)) => Some(s.to_string()),
        _ => None,
    };
    let flags = match call.args().and_then(|a| a.get(2)) {
        Some(DexValue::Int(f)) => *f,
        _ => 0,
    };
    call.vm()
        .enqueue_pop_fragment_back_stack(call.arg(0), name, None, flags);
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn fm_pop_back_stack_id_void(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let id = match call.args().and_then(|a| a.get(1)) {
        Some(DexValue::Int(i)) => *i,
        _ => return Ok(Some(DexExecutionResult::Void)),
    };
    let flags = match call.args().and_then(|a| a.get(2)) {
        Some(DexValue::Int(f)) => *f,
        _ => 0,
    };
    call.vm()
        .enqueue_pop_fragment_back_stack(call.arg(0), None, Some(id), flags);
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn fm_pop_back_stack_immediate(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let popped =
        call.vm()
            .pop_fragment_back_stack_immediate(call.arg(0), None, None, 0, call.depth())?;
    Ok(Some(DexExecutionResult::Int(i32::from(popped))))
}

pub(crate) fn fm_pop_back_stack_name_immediate(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let name = match call.args().and_then(|a| a.get(1)) {
        Some(DexValue::String(s)) => Some(s.to_string()),
        _ => None,
    };
    let flags = match call.args().and_then(|a| a.get(2)) {
        Some(DexValue::Int(f)) => *f,
        _ => 0,
    };
    let popped = call.vm().pop_fragment_back_stack_immediate(
        call.arg(0),
        name.as_deref(),
        None,
        flags,
        call.depth(),
    )?;
    Ok(Some(DexExecutionResult::Int(i32::from(popped))))
}

pub(crate) fn fm_pop_back_stack_id_immediate(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let id = match call.args().and_then(|a| a.get(1)) {
        Some(DexValue::Int(i)) => *i,
        _ => return Ok(Some(DexExecutionResult::Int(0))),
    };
    let flags = match call.args().and_then(|a| a.get(2)) {
        Some(DexValue::Int(f)) => *f,
        _ => 0,
    };
    let popped = call.vm().pop_fragment_back_stack_immediate(
        call.arg(0),
        None,
        Some(id),
        flags,
        call.depth(),
    )?;
    Ok(Some(DexExecutionResult::Int(i32::from(popped))))
}

pub(crate) fn fm_get_back_stack_entry_count(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let count = call.vm().fragment_back_stack_entry_count(call.arg(0));
    Ok(Some(DexExecutionResult::Int(count)))
}

pub(crate) fn fm_add_back_stack_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(listener) = call.args().and_then(|a| a.get(1)).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if call.value_is_object_like(&listener) {
        call.vm()
            .add_fragment_back_stack_listener(call.arg(0), listener);
    }
    Ok(Some(DexExecutionResult::Void))
}

pub(crate) fn fm_remove_back_stack_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(listener) = call.args().and_then(|a| a.get(1)) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if call.value_is_object_like(listener) {
        call.vm()
            .remove_fragment_back_stack_listener(call.arg(0), listener);
    }
    Ok(Some(DexExecutionResult::Void))
}
