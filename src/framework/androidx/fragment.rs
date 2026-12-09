use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::android::app::fragment::{
    find_fragment_by_id, find_fragment_by_tag, fm_add_back_stack_listener,
    fm_execute_pending_transactions, fm_get_back_stack_entry_count, fm_pop_back_stack_id_immediate,
    fm_pop_back_stack_id_void, fm_pop_back_stack_immediate, fm_pop_back_stack_name_immediate,
    fm_pop_back_stack_name_void, fm_pop_back_stack_void, fm_remove_back_stack_listener,
    fragment_get_activity, fragment_on_attach_context, return_null, transaction_add_container,
    transaction_add_tag, transaction_add_to_back_stack, transaction_commit, transaction_commit_now,
    transaction_remove, transaction_replace,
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
            // cite: androidx Fragment.java#onAttach, onCreate, onCreateView, onViewCreated, onActivityCreated, onViewStateRestored, onStart, onResume, onSaveInstanceState, onPause, onStop, onDestroyView, onDestroy, onDetach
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
                handler: fm_execute_pending_transactions,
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
            // cite: androidx FragmentTransaction.java#add, replace, remove, addToBackStack
            MethodSpec {
                name: "add",
                proto: "(Landroidx/fragment/app/Fragment;Ljava/lang/String;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_add_tag,
            },
            MethodSpec {
                name: "add",
                proto: "(ILandroidx/fragment/app/Fragment;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_add_container,
            },
            MethodSpec {
                name: "add",
                proto: "(ILandroidx/fragment/app/Fragment;Ljava/lang/String;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_add_container,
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
                name: "remove",
                proto: "(Landroidx/fragment/app/Fragment;)Landroidx/fragment/app/FragmentTransaction;",
                handler: transaction_remove,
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
                handler: transaction_commit_now,
            },
            MethodSpec {
                name: "commitNowAllowingStateLoss",
                proto: "()V",
                handler: transaction_commit_now,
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

fn androidx_begin_transaction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let tx = call
        .vm()
        .begin_fragment_transaction(call.arg(0), "Landroidx/fragment/app/FragmentTransaction;");
    Ok(Some(DexExecutionResult::Value(tx)))
}
