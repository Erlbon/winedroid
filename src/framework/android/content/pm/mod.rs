use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::content::intent::component_name_class_field;
use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::prelude::map_identity_key;
use crate::framework::vm::FrameworkVm;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, InstanceFieldSpec, MethodSpec,
    StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base PackageManager.java#PackageManager, NameNotFoundException, GET_META_DATA
// cite: frameworks-base PackageItemInfo.java#PackageItemInfo
// cite: frameworks-base ComponentInfo.java#ComponentInfo
// cite: frameworks-base ApplicationInfo.java#ApplicationInfo
// cite: frameworks-base PackageInfo.java#PackageInfo
// cite: frameworks-base ActivityInfo.java#ActivityInfo
// cite: frameworks-base ProviderInfo.java#ProviderInfo
// cite: frameworks-base ServiceInfo.java#ServiceInfo
// cite: frameworks-base ResolveInfo.java#ResolveInfo
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base PackageManager.java#GET_META_DATA, GET_PROVIDERS, GET_SERVICES
            StaticFieldSpec {
                name: "GET_SERVICES",
                type_descriptor: "I",
                value: StaticFieldValue::Int(4),
            },
            StaticFieldSpec {
                name: "GET_PROVIDERS",
                type_descriptor: "I",
                value: StaticFieldValue::Int(8),
            },
            StaticFieldSpec {
                name: "GET_META_DATA",
                type_descriptor: "I",
                value: StaticFieldValue::Int(128),
            },
        ],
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
            // cite: frameworks-base PackageManager.java#getServiceInfo
            MethodSpec {
                name: "getServiceInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ServiceInfo;",
                handler: get_service_info,
            },
            // cite: frameworks-base PackageManager.java#getProviderInfo
            MethodSpec {
                name: "getProviderInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ProviderInfo;",
                handler: get_provider_info,
            },
            // cite: frameworks-base PackageManager.java#getApplicationInfo
            MethodSpec {
                name: "getApplicationInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/ApplicationInfo;",
                handler: get_application_info,
            },
            // cite: frameworks-base PackageManager.java#resolveActivity
            MethodSpec {
                name: "resolveActivity",
                proto: "(Landroid/content/Intent;I)Landroid/content/pm/ResolveInfo;",
                handler: resolve_activity,
            },
            // cite: frameworks-base PackageManager.java#resolveService
            MethodSpec {
                name: "resolveService",
                proto: "(Landroid/content/Intent;I)Landroid/content/pm/ResolveInfo;",
                handler: resolve_activity,
            },
            // cite: frameworks-base PackageManager.java#queryIntentServices
            MethodSpec {
                name: "queryIntentServices",
                proto: "(Landroid/content/Intent;I)Ljava/util/List;",
                handler: query_empty_list,
            },
            // cite: frameworks-base PackageManager.java#getPackageInfo
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;Landroid/content/pm/PackageManager$PackageInfoFlags;)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
            // cite: frameworks-base PackageManager.java#getInstallerPackageName
            MethodSpec {
                name: "getInstallerPackageName",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: return_null,
            },
            // cite: frameworks-base PackageManager.java#getApplicationLabel
            MethodSpec {
                name: "getApplicationLabel",
                proto: "(Landroid/content/pm/ApplicationInfo;)Ljava/lang/CharSequence;",
                handler: get_application_label,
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
    // cite: frameworks-base PackageManager.java#PackageInfoFlags, of
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager$PackageInfoFlags;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "of",
            proto: "(J)Landroid/content/pm/PackageManager$PackageInfoFlags;",
            handler: package_info_flags_of,
        }],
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
        instance_fields: &[
            InstanceFieldSpec {
                name: "name",
                type_descriptor: "Ljava/lang/String;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "packageName",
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
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ComponentInfo;",
        superclass: Some("Landroid/content/pm/PackageItemInfo;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            InstanceFieldSpec {
                name: "applicationInfo",
                type_descriptor: "Landroid/content/pm/ApplicationInfo;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "enabled",
                type_descriptor: "Z",
                default: default_one,
                writable: true,
            },
            InstanceFieldSpec {
                name: "exported",
                type_descriptor: "Z",
                default: default_zero,
                writable: true,
            },
        ],
        methods: &[],
    },
    // cite: frameworks-base ApplicationInfo.java#ApplicationInfo, sourceDir, publicSourceDir, dataDir
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ApplicationInfo;",
        superclass: Some("Landroid/content/pm/PackageItemInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            InstanceFieldSpec {
                name: "sourceDir",
                type_descriptor: "Ljava/lang/String;",
                default: application_info_source_dir,
                writable: true,
            },
            InstanceFieldSpec {
                name: "publicSourceDir",
                type_descriptor: "Ljava/lang/String;",
                default: application_info_source_dir,
                writable: true,
            },
            InstanceFieldSpec {
                name: "dataDir",
                type_descriptor: "Ljava/lang/String;",
                default: application_info_data_dir,
                writable: true,
            },
        ],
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
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ProviderInfo;",
        superclass: Some("Landroid/content/pm/ComponentInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            InstanceFieldSpec {
                name: "authority",
                type_descriptor: "Ljava/lang/String;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "readPermission",
                type_descriptor: "Ljava/lang/String;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "writePermission",
                type_descriptor: "Ljava/lang/String;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "initOrder",
                type_descriptor: "I",
                default: default_zero,
                writable: true,
            },
        ],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ServiceInfo;",
        superclass: Some("Landroid/content/pm/ComponentInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[InstanceFieldSpec {
            name: "permission",
            type_descriptor: "Ljava/lang/String;",
            default: default_null,
            writable: true,
        }],
        methods: &[],
    },
];

fn default_zero(_ctx: &FrameworkFieldContext<'_>, _object: &DexValue) -> Option<DexValue> {
    Some(DexValue::Int(0))
}

fn default_one(_ctx: &FrameworkFieldContext<'_>, _object: &DexValue) -> Option<DexValue> {
    Some(DexValue::Int(1))
}

fn resolve_meta_data_dex_value(
    vm: &dyn FrameworkVm,
    value: &crate::manifest::MetaDataValue,
) -> DexValue {
    use crate::manifest::MetaDataValue;
    use crate::resource_table::ResourcePrimitive;
    // cite: frameworks-base PackageParser.java#parseMetaData
    match value {
        MetaDataValue::String(s) => DexValue::String(Rc::from(s.as_str())),
        MetaDataValue::Integer(i) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{i}")))
        }
        MetaDataValue::Boolean(b) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Boolean;:{b}")))
        }
        MetaDataValue::Float(f) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Float;:{:08x}", f.to_bits())))
        }
        MetaDataValue::ResourceId(res_id) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", *res_id as i32)))
        }
        MetaDataValue::Reference(res_id) => match vm.resolve_resource_value(*res_id) {
            Ok(Some(rv)) => match rv.value {
                ResourcePrimitive::Integer(i) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{i}")))
                }
                ResourcePrimitive::Hex(h) | ResourcePrimitive::Color(h) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", h as i32)))
                }
                ResourcePrimitive::Boolean(b) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Boolean;:{b}")))
                }
                ResourcePrimitive::Float(bits) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Float;:{bits:08x}")))
                }
                ResourcePrimitive::String(s) => DexValue::String(Rc::from(s.as_str())),
                _ => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", *res_id as i32)))
                }
            },
            _ => DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", *res_id as i32))),
        },
    }
}

fn build_meta_data_bundle(
    vm: &dyn FrameworkVm,
    entries: &[crate::manifest::MetaDataEntry],
) -> DexValue {
    if entries.is_empty() {
        return DexValue::Null;
    }
    let bundle = vm.allocate_object("Landroid/os/Bundle;".to_owned());
    let key = map_identity_key(&bundle);
    let resolved: Vec<(String, DexValue)> = entries
        .iter()
        .map(|entry| {
            (
                entry.name.clone(),
                resolve_meta_data_dex_value(vm, &entry.value),
            )
        })
        .collect();
    let mut collections = vm.framework().collections.borrow_mut();
    for (name, value) in resolved {
        collections
            .bundle_entries
            .insert((key.clone(), name), value);
    }
    bundle
}

fn write_package_item_fields(
    vm: &dyn FrameworkVm,
    target: &DexValue,
    name: &str,
    meta_data: &[crate::manifest::MetaDataEntry],
    include_meta_data: bool,
) {
    let package_name = vm.package_name().unwrap_or_default().to_owned();
    vm.write_stored_instance_field(
        target,
        &DexFieldId {
            class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
            name: "name".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
        },
        DexValue::String(Rc::from(name)),
    );
    vm.write_stored_instance_field(
        target,
        &DexFieldId {
            class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
            name: "packageName".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
        },
        DexValue::String(Rc::from(package_name)),
    );
    if include_meta_data {
        let bundle = build_meta_data_bundle(vm, meta_data);
        vm.write_stored_instance_field(
            target,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
                name: "metaData".to_owned(),
                type_descriptor: "Landroid/os/Bundle;".to_owned(),
            },
            bundle,
        );
    }
}

// cite: frameworks-base ProviderInfo.java#ProviderInfo, authority, initOrder
pub(crate) fn build_provider_info(
    vm: &dyn FrameworkVm,
    provider: &crate::manifest::Provider,
) -> DexValue {
    let info = vm.allocate_object("Landroid/content/pm/ProviderInfo;".to_owned());
    write_package_item_fields(vm, &info, &provider.name, &provider.meta_data, true);
    vm.write_stored_instance_field(
        &info,
        &DexFieldId {
            class_descriptor: "Landroid/content/pm/ComponentInfo;".to_owned(),
            name: "enabled".to_owned(),
            type_descriptor: "Z".to_owned(),
        },
        DexValue::Int(i32::from(provider.is_enabled())),
    );
    vm.write_stored_instance_field(
        &info,
        &DexFieldId {
            class_descriptor: "Landroid/content/pm/ComponentInfo;".to_owned(),
            name: "exported".to_owned(),
            type_descriptor: "Z".to_owned(),
        },
        DexValue::Int(i32::from(provider.exported.unwrap_or(false))),
    );
    let authority = provider
        .authorities
        .as_deref()
        .map(|s| DexValue::String(Rc::from(s)))
        .unwrap_or(DexValue::Null);
    vm.write_stored_instance_field(
        &info,
        &DexFieldId {
            class_descriptor: "Landroid/content/pm/ProviderInfo;".to_owned(),
            name: "authority".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
        },
        authority,
    );
    vm.write_stored_instance_field(
        &info,
        &DexFieldId {
            class_descriptor: "Landroid/content/pm/ProviderInfo;".to_owned(),
            name: "initOrder".to_owned(),
            type_descriptor: "I".to_owned(),
        },
        DexValue::Int(provider.init_order),
    );
    info
}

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

// cite: frameworks-base PackageManager.java#getServiceInfo, GET_META_DATA
fn get_service_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_pm, component, DexValue::Int(flags)]) = call.args() else {
        return Ok(None);
    };
    let include_meta_data = (*flags & 128) != 0;
    let class_name = call
        .read_field(component, &component_name_class_field())
        .and_then(|value| call.vm().string_text(&value));
    let Some(class_name) = class_name else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let matched = call
        .vm()
        .manifest_services()
        .iter()
        .find(|service| service.name == class_name)
        .cloned();
    let Some(service) = matched else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let info = call.alloc_object("Landroid/content/pm/ServiceInfo;");
    write_package_item_fields(
        call.vm(),
        &info,
        &service.name,
        &service.meta_data,
        include_meta_data,
    );
    Ok(Some(DexExecutionResult::Value(info)))
}

// cite: frameworks-base PackageManager.java#getProviderInfo, GET_META_DATA
fn get_provider_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_pm, component, DexValue::Int(flags)]) = call.args() else {
        return Ok(None);
    };
    let include_meta_data = (*flags & 128) != 0;
    let class_name = call
        .read_field(component, &component_name_class_field())
        .and_then(|value| call.vm().string_text(&value));
    let Some(class_name) = class_name else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let matched = call
        .vm()
        .manifest_providers()
        .iter()
        .find(|provider| provider.name == class_name)
        .cloned();
    let Some(provider) = matched else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let info = build_provider_info(call.vm(), &provider);
    if !include_meta_data {
        call.vm().write_stored_instance_field(
            &info,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
                name: "metaData".to_owned(),
                type_descriptor: "Landroid/os/Bundle;".to_owned(),
            },
            DexValue::Null,
        );
    }
    Ok(Some(DexExecutionResult::Value(info)))
}

// cite: frameworks-base PackageManager.java#getApplicationInfo, GET_META_DATA
fn get_application_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_pm, pkg_arg, DexValue::Int(flags)]) = call.args() else {
        return Ok(None);
    };
    let include_meta_data = (*flags & 128) != 0;
    let Some(pkg_name) = call.vm().string_text(pkg_arg) else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    if call.vm().package_name() != Some(pkg_name.as_str()) {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let info = call.alloc_object("Landroid/content/pm/ApplicationInfo;");
    let meta = call.vm().manifest_application_meta_data().to_vec();
    write_package_item_fields(call.vm(), &info, &pkg_name, &meta, include_meta_data);
    Ok(Some(DexExecutionResult::Value(info)))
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

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn query_empty_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let list = call.alloc_object("Ljava/util/ArrayList;");
    let key = call.value_identity_key(&list);
    call.collections_mut().list_entries.insert(key, Vec::new());
    Ok(Some(DexExecutionResult::Value(list)))
}

// cite: frameworks-base PackageManager.java#getApplicationLabel
fn get_application_label(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let label = call.vm().bootstrap_process_name();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        label,
    )))))
}

// cite: frameworks-base PackageManager.java#PackageInfoFlags, of
fn package_info_flags_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let flags = call.alloc_object("Landroid/content/pm/PackageManager$PackageInfoFlags;");
    Ok(Some(DexExecutionResult::Value(flags)))
}

// cite: frameworks-base ApplicationInfo.java#sourceDir, publicSourceDir
fn application_info_source_dir(
    _ctx: &FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::String(Rc::from("/data/app/base.apk")))
}

// cite: frameworks-base ApplicationInfo.java#dataDir
fn application_info_data_dir(
    _ctx: &FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::String(Rc::from("/data/data/app")))
}
