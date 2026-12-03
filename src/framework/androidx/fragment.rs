use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::app::fragment::{
    find_fragment_by_id, find_fragment_by_tag, fm_add_back_stack_listener,
    fm_get_back_stack_entry_count, fm_pop_back_stack_id_immediate, fm_pop_back_stack_id_void,
    fm_pop_back_stack_immediate, fm_pop_back_stack_name_immediate, fm_pop_back_stack_name_void,
    fm_pop_back_stack_void, fm_remove_back_stack_listener, fragment_get_activity,
    transaction_add_to_back_stack, transaction_commit, transaction_commit_void,
    transaction_replace,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: androidx Fragment.java#Fragment
// cite: androidx FragmentManager.java#FragmentManager, OnBackStackChangedListener, POP_BACK_STACK_INCLUSIVE
// cite: androidx FragmentTransaction.java#FragmentTransaction
// cite: androidx FragmentController.java#FragmentController
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroidx/fragment/app/Fragment;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroidx/lifecycle/LifecycleOwner;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx Fragment.java#getActivity, getContext
            MethodSpec {
                name: "getActivity",
                proto: "()Landroidx/fragment/app/FragmentActivity;",
                handler: fragment_get_activity,
            },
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
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/fragment/app/FragmentManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[
            // cite: androidx FragmentManager.java#POP_BACK_STACK_INCLUSIVE
            StaticFieldSpec {
                name: "POP_BACK_STACK_INCLUSIVE",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: androidx FragmentManager.java#beginTransaction, executePendingTransactions, findFragmentByTag, findFragmentById, popBackStack, popBackStackImmediate, getBackStackEntryCount, addOnBackStackChangedListener, removeOnBackStackChangedListener
            MethodSpec {
                name: "beginTransaction",
                proto: "()Landroidx/fragment/app/FragmentTransaction;",
                handler: androidx_begin_transaction,
            },
            MethodSpec {
                name: "executePendingTransactions",
                proto: "()Z",
                handler: return_one,
            },
            MethodSpec {
                name: "findFragmentByTag",
                proto: "(Ljava/lang/String;)Landroidx/fragment/app/Fragment;",
                handler: find_fragment_by_tag,
            },
            MethodSpec {
                name: "findFragmentById",
                proto: "(I)Landroidx/fragment/app/Fragment;",
                handler: find_fragment_by_id,
            },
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
                proto: "(Landroidx/fragment/app/FragmentManager$OnBackStackChangedListener;)V",
                handler: fm_add_back_stack_listener,
            },
            MethodSpec {
                name: "removeOnBackStackChangedListener",
                proto: "(Landroidx/fragment/app/FragmentManager$OnBackStackChangedListener;)V",
                handler: fm_remove_back_stack_listener,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/fragment/app/FragmentManager$OnBackStackChangedListener;",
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
        descriptor: "Landroidx/fragment/app/FragmentTransaction;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx FragmentTransaction.java#add, replace, addToBackStack
            MethodSpec {
                name: "add",
                proto: "(ILandroidx/fragment/app/Fragment;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            MethodSpec {
                name: "add",
                proto: "(ILandroidx/fragment/app/Fragment;Ljava/lang/String;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            MethodSpec {
                name: "replace",
                proto: "(ILandroidx/fragment/app/Fragment;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            MethodSpec {
                name: "replace",
                proto: "(ILandroidx/fragment/app/Fragment;Ljava/lang/String;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            MethodSpec {
                name: "addToBackStack",
                proto: "(Ljava/lang/String;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_add_to_back_stack,
            },
            // cite: androidx FragmentTransaction.java#commit, commitAllowingStateLoss, commitNow, commitNowAllowingStateLoss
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
                handler: transaction_commit_void,
            },
            MethodSpec {
                name: "commitNowAllowingStateLoss",
                proto: "()V",
                handler: transaction_commit_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/fragment/app/FragmentController;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx FragmentController.java#dispatchCreate
            MethodSpec {
                name: "dispatchCreate",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn androidx_begin_transaction(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroidx/fragment/app/FragmentTransaction;"),
    ))))
}
