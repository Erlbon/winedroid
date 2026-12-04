use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, InstanceFieldSpec, MethodSpec,
    ACC_ABSTRACT, ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base PackageManager.java#PackageManager, NameNotFoundException
// cite: frameworks-base PackageItemInfo.java#PackageItemInfo
// cite: frameworks-base ComponentInfo.java#ComponentInfo
// cite: frameworks-base ApplicationInfo.java#ApplicationInfo
// cite: frameworks-base PackageInfo.java#PackageInfo
// cite: frameworks-base ActivityInfo.java#ActivityInfo
// cite: frameworks-base ResolveInfo.java#ResolveInfo
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PackageManager.java#hasSystemFeature
            MethodSpec {
                name: "hasSystemFeature",
                proto: "(Ljava/lang/String;)Z",
                handler: return_zero,
            },
            // cite: frameworks-base ApplicationPackageManager.java#checkPermission
            MethodSpec {
                name: "checkPermission",
                proto: "(Ljava/lang/String;Ljava/lang/String;)I",
                handler: check_permission,
            },
            // cite: frameworks-base PackageManager.java#getActivityInfo
            MethodSpec {
                name: "getActivityInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ActivityInfo;",
                handler: get_activity_info,
            },
            // cite: frameworks-base PackageManager.java#resolveActivity
            MethodSpec {
                name: "resolveActivity",
                proto: "(Landroid/content/Intent;I)Landroid/content/pm/ResolveInfo;",
                handler: resolve_activity,
            },
            // cite: frameworks-base PackageManager.java#getPackageInfo
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager$NameNotFoundException;",
        superclass: Some("Landroid/util/AndroidException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ResolveInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[InstanceFieldSpec {
            name: "activityInfo",
            type_descriptor: "Landroid/content/pm/ActivityInfo;",
            default: default_null,
            writable: true,
        }],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageItemInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ComponentInfo;",
        superclass: Some("Landroid/content/pm/PackageItemInfo;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ApplicationInfo;",
        superclass: Some("Landroid/content/pm/PackageItemInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[InstanceFieldSpec {
            name: "applicationInfo",
            type_descriptor: "Landroid/content/pm/ApplicationInfo;",
            default: package_info_application_info,
            writable: true,
        }],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ActivityInfo;",
        superclass: Some("Landroid/content/pm/ComponentInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            InstanceFieldSpec {
                name: "parentActivityName",
                type_descriptor: "Ljava/lang/String;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "metaData",
                type_descriptor: "Landroid/os/Bundle;",
                default: default_null,
                writable: true,
            },
        ],
        methods: &[],
    },
];

fn package_info_application_info(
    _ctx: &FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/content/pm/PackageInfo;.applicationInfo:Landroid/content/pm/ApplicationInfo;",
    )))
}

fn default_null(_ctx: &FrameworkFieldContext<'_>, _object: &DexValue) -> Option<DexValue> {
    Some(DexValue::Null)
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn check_permission(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .package_manager_check_permission(invocation)
        .map(DexExecutionResult::Int))
}

fn get_activity_info(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/pm/ActivityInfo;.bootstrap"),
    ))))
}

// cite: frameworks-base PackageManager.java#resolveActivity
fn resolve_activity(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base PackageManager.java#getPackageInfo
fn get_package_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(pkg_arg) = call.arg(1) else {
        return Ok(None);
    };
    let Some(pkg_name) = call.vm().string_text(pkg_arg) else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    if call.vm().package_name() == Some(pkg_name.as_str()) {
        let info = call.alloc_object("Landroid/content/pm/PackageInfo;");
        return Ok(Some(DexExecutionResult::Value(info)));
    }
    let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
    Ok(Some(DexExecutionResult::Throw(ex)))
}
