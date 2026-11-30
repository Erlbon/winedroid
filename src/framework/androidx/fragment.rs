use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::android::app::fragment::{
    fragment_get_activity, transaction_commit, transaction_commit_void, transaction_replace,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_PUBLIC,
};

// cite: androidx Fragment.java#Fragment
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
        descriptor: "Landroidx/fragment/app/FragmentTransaction;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx FragmentTransaction.java#replace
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
