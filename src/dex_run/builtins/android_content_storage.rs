use super::super::*;

impl DexProgram {
    pub(super) fn invoke_android_content_storage_builtin(
        &self,
        method: &DexMethodId,
        invocation: Option<&DexInvocation>,
    ) -> Option<DexExecutionResult> {
        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getFlags"
            && method.proto.descriptor_is("()I")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "putIntegerArrayListExtra"
            && method.proto.descriptor()
                == "(Ljava/lang/String;Ljava/util/ArrayList;)Landroid/content/Intent;"
        {
            let invocation = invocation?;
            let intent = self.put_intent_extra(invocation)?;

            return Some(DexExecutionResult::Value(intent));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getIntegerArrayListExtra"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;)Ljava/util/ArrayList;")
        {
            let invocation = invocation?;
            let value = self.get_intent_extra(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "<init>"
            && method
                .proto
                .descriptor_is("(Landroid/content/Context;Ljava/lang/Class;)V")
        {
            let invocation = invocation?;
            self.initialize_intent_for_class(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "<init>"
            && method.proto.descriptor_is("(Ljava/lang/String;)V")
        {
            let invocation = invocation?;
            self.initialize_intent_for_action(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "<init>"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;Landroid/net/Uri;)V")
        {
            let invocation = invocation?;
            self.initialize_intent_for_action_and_uri(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getData"
            && method.proto.descriptor_is("()Landroid/net/Uri;")
        {
            let invocation = invocation?;
            let value = self.intent_data(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "setData"
            && method
                .proto
                .descriptor_is("(Landroid/net/Uri;)Landroid/content/Intent;")
        {
            let invocation = invocation?;
            let value = self.set_intent_data(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        // cite: frameworks-base Intent.java#setAction
        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "setAction"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;)Landroid/content/Intent;")
        {
            let invocation = invocation?;
            let value = self.set_intent_action(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getAction"
            && method.proto.descriptor_is("()Ljava/lang/String;")
        {
            let invocation = invocation?;
            let value = self.intent_action(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        // cite: frameworks-base Intent.java#setDataAndType
        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "setDataAndType"
            && method.proto.descriptor()
                == "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;"
        {
            let invocation = invocation?;
            let value = self.set_intent_data_and_type(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        // cite: frameworks-base Intent.java#getType, mType
        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getType"
            && method.proto.descriptor_is("()Ljava/lang/String;")
        {
            let invocation = invocation?;
            if !dex_value_is_object_like(invocation.arguments.first()?) {
                return None;
            }

            return Some(DexExecutionResult::Value(
                self.read_stored_instance_field(
                    &invocation.arguments[0],
                    &DexFieldId {
                        class_descriptor: "Landroid/content/Intent;".to_owned(),
                        type_descriptor: "Ljava/lang/String;".to_owned(),
                        name: "mType".to_owned(),
                    },
                )
                .unwrap_or(DexValue::Null),
            ));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getType"
            && method.proto.descriptor_is("()Ljava/lang/String;")
        {
            let invocation = invocation?;
            let value = self.intent_type(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Intent;"
            && method.name == "getExtras"
            && method.proto.descriptor_is("()Landroid/os/Bundle;")
        {
            return Some(DexExecutionResult::Value(DexValue::Null));
        }

        if method.class_descriptor == "Landroid/content/IntentFilter;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/IntentFilter;"
            && method.name == "addAction"
            && method.proto.descriptor_is("(Ljava/lang/String;)V")
        {
            let invocation = invocation?;
            self.add_intent_filter_action(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/IntentFilter;"
            && method.name == "countActions"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.intent_filter_action_count(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/content/BroadcastReceiver;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/ComponentName;"
            && method.name == "<init>"
            && method
                .proto
                .descriptor_is("(Landroid/content/Context;Ljava/lang/Class;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getApplicationContext"
            && method.proto.descriptor_is("()Landroid/content/Context;")
        {
            return Some(DexExecutionResult::Value(self.application_value()));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getCacheDir"
            && method.proto.descriptor_is("()Ljava/io/File;")
        {
            let invocation = invocation?;
            let value = self.context_private_directory_file(invocation, "cache")?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getFilesDir"
            && method.proto.descriptor_is("()Ljava/io/File;")
        {
            let invocation = invocation?;
            let value = self.context_private_directory_file(invocation, "files")?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getExternalFilesDirs"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;)[Ljava/io/File;")
        {
            let invocation = invocation?;
            let value = self.context_external_files_dirs(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getDataDir"
            && method.proto.descriptor_is("()Ljava/io/File;")
        {
            let invocation = invocation?;
            let value = self.context_data_dir_file(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getNoBackupFilesDir"
            && method.proto.descriptor_is("()Ljava/io/File;")
        {
            let invocation = invocation?;
            let value = self.context_private_directory_file(invocation, "no_backup")?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getCodeCacheDir"
            && method.proto.descriptor_is("()Ljava/io/File;")
        {
            let invocation = invocation?;
            let value = self.context_private_directory_file(invocation, "code_cache")?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getSharedPreferencesPath"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;)Ljava/io/File;")
        {
            let invocation = invocation?;
            return self.context_shared_preferences_path_file(invocation);
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "createDeviceProtectedStorageContext"
            && method.proto.descriptor_is("()Landroid/content/Context;")
        {
            let invocation = invocation?;
            let context = context_receiver(invocation)?;
            let value = self.create_private_storage_context(
                context,
                crate::guest_filesystem::PrivateStorageKind::DeviceProtected,
            )?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "createCredentialProtectedStorageContext"
            && method.proto.descriptor_is("()Landroid/content/Context;")
        {
            let invocation = invocation?;
            let context = context_receiver(invocation)?;
            let value = self.create_private_storage_context(
                context,
                crate::guest_filesystem::PrivateStorageKind::CredentialProtected,
            )?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "isDeviceProtectedStorage"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let context = context_receiver(invocation)?;
            let value = self.context_is_private_storage(
                context,
                crate::guest_filesystem::PrivateStorageKind::DeviceProtected,
            )?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "isCredentialProtectedStorage"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let context = context_receiver(invocation)?;
            let value = self.context_is_private_storage(
                context,
                crate::guest_filesystem::PrivateStorageKind::CredentialProtected,
            )?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "getDatabasePath"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;)Ljava/io/File;")
        {
            let invocation = invocation?;
            return self.context_database_path_file(invocation);
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "registerComponentCallbacks"
            && method
                .proto
                .descriptor_is("(Landroid/content/ComponentCallbacks;)V")
        {
            let invocation = invocation?;
            self.register_component_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "unregisterComponentCallbacks"
            && method
                .proto
                .descriptor_is("(Landroid/content/ComponentCallbacks;)V")
        {
            let invocation = invocation?;
            self.unregister_component_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "unregisterReceiver"
            && method
                .proto
                .descriptor_is("(Landroid/content/BroadcastReceiver;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/content/Context;"
            && method.name == "registerReceiver"
            && method.proto.descriptor()
                == "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;"
        {
            return Some(DexExecutionResult::Value(DexValue::Null));
        }

        if method.class_descriptor == "Landroid/content/pm/PackageManager;"
            && method.name == "hasSystemFeature"
            && method.proto.descriptor_is("(Ljava/lang/String;)Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/content/pm/PackageManager;"
            && method.name == "checkPermission"
            && method
                .proto
                .descriptor_is("(Ljava/lang/String;Ljava/lang/String;)I")
        {
            let invocation = invocation?;
            let value = self.package_manager_check_permission(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/content/pm/PackageManager;"
            && method.name == "getActivityInfo"
            && method.proto.descriptor()
                == "(Landroid/content/ComponentName;I)Landroid/content/pm/ActivityInfo;"
        {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/content/pm/ActivityInfo;.bootstrap"),
            )));
        }

        None
    }

    fn context_data_dir_file(&self, invocation: &DexInvocation) -> Option<DexValue> {
        // cite: frameworks-base ContextImpl.java#getDataDir
        let context = context_receiver(invocation)?;
        let storage = self.context_private_storage_kind(context)?;
        let path = self
            .guest_filesystem
            .as_ref()?
            .private_guest_path(storage, "");
        Some(DexValue::Reference(std::rc::Rc::from(format!(
            "Ljava/io/File;:{path}"
        ))))
    }

    fn context_private_directory_file(
        &self,
        invocation: &DexInvocation,
        child: &str,
    ) -> Option<DexValue> {
        // cite: frameworks-base ContextImpl.java#getFilesDir, getNoBackupFilesDir, getCacheDir, getCodeCacheDir, getDataDir
        let context = context_receiver(invocation)?;
        let path = self.ensure_context_private_directory(context, child)?;
        Some(DexValue::Reference(std::rc::Rc::from(format!(
            "Ljava/io/File;:{path}"
        ))))
    }

    // cite: frameworks-base ContextImpl.java#getExternalFilesDirs
    // cite: frameworks-base Environment.java#buildExternalStorageAppFilesDirs, buildPaths
    fn context_external_files_dirs(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let _context = context_receiver(invocation)?;
        match &invocation.arguments[1] {
            DexValue::String(type_name) => {
                self.build_external_files_dirs_array(Some(type_name.as_ref()))
            }
            DexValue::Null | DexValue::Int(0) => self.build_external_files_dirs_array(None),
            _ => None,
        }
    }

    fn build_external_files_dirs_array(&self, type_name: Option<&str>) -> Option<DexValue> {
        let package_name = self.package_name.as_deref()?;
        let mut guest_path = format!(
            "{}/Android/data/{package_name}/files",
            crate::external_storage::GUEST_PRIMARY_EXTERNAL_ROOT
        );
        if let Some(type_name) = type_name {
            guest_path.push('/');
            guest_path.push_str(type_name);
        }

        if let Some(filesystem) = self.guest_filesystem.as_ref() {
            if let Ok(resolved) = filesystem.resolve(
                &guest_path,
                crate::external_storage::ExternalStorageAccess::Write,
                &self.external_storage_policy,
            ) {
                let _ = resolved.mkdir_all();
            }
        }

        Some(self.allocate_filled_array(
            "[Ljava/io/File;".to_owned(),
            vec![DexValue::Reference(std::rc::Rc::from(format!(
                "Ljava/io/File;:{guest_path}"
            )))],
        ))
    }

    fn context_database_path_file(&self, invocation: &DexInvocation) -> Option<DexExecutionResult> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let context = context_receiver(invocation)?;
        let storage = self.context_private_storage_kind(context)?;

        let DexValue::String(name) = &invocation.arguments[1] else {
            return None;
        };
        if name.is_empty() {
            return Some(DexExecutionResult::Throw(self.allocate_object(
                "Ljava/lang/StringIndexOutOfBoundsException;".to_owned(),
            )));
        }
        let filesystem = self.guest_filesystem.as_ref()?;

        // cite: frameworks-base ContextImpl.java#getDatabasePath, getDatabasesDir, makeFilename
        let path = if name.starts_with('/') {
            let path = crate::guest_filesystem::normalize_guest_file_path(name);
            self.try_create_absolute_database_parent(&path);
            path
        } else {
            if name.contains('/') {
                return Some(DexExecutionResult::Throw(
                    self.allocate_object("Ljava/lang/IllegalArgumentException;".to_owned()),
                ));
            }
            let database_dir = filesystem.private_guest_path(storage, "databases");
            if let Ok(directory) = filesystem.resolve(
                &database_dir,
                crate::external_storage::ExternalStorageAccess::Write,
                &self.external_storage_policy,
            ) {
                let _ = directory.mkdir_all();
            }
            format!("{database_dir}/{name}")
        };

        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from(format!("Ljava/io/File;:{path}")),
        )))
    }

    fn package_manager_check_permission(&self, invocation: &DexInvocation) -> Option<i32> {
        if invocation.arguments.len() != 3 {
            return None;
        }
        let DexValue::String(permission) = &invocation.arguments[1] else {
            return None;
        };
        let DexValue::String(package_name) = &invocation.arguments[2] else {
            return None;
        };

        // cite: frameworks-base ApplicationPackageManager.java#checkPermission
        // cite: frameworks-base PermissionManager.java#checkPackageNamePermission
        if package_name.as_ref() != self.bootstrap_process_name() {
            return Some(ANDROID_PERMISSION_DENIED);
        }

        let granted = self
            .external_storage_policy
            .permission_granted(permission)
            .unwrap_or(true);

        Some(if granted {
            ANDROID_PERMISSION_GRANTED
        } else {
            ANDROID_PERMISSION_DENIED
        })
    }

    fn context_shared_preferences_path_file(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexExecutionResult> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let context = context_receiver(invocation)?;
        let DexValue::String(name) = &invocation.arguments[1] else {
            return None;
        };
        if name.contains('/') {
            return Some(DexExecutionResult::Throw(
                self.allocate_object("Ljava/lang/IllegalArgumentException;".to_owned()),
            ));
        }
        let directory = self.ensure_context_private_directory(context, "shared_prefs")?;
        let path = format!("{directory}/{name}.xml");

        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from(format!("Ljava/io/File;:{path}")),
        )))
    }

    fn ensure_context_private_directory(&self, context: &DexValue, child: &str) -> Option<String> {
        let filesystem = self.guest_filesystem.as_ref()?;
        let storage = self.context_private_storage_kind(context)?;
        let guest_path = filesystem.private_guest_path(storage, child);
        if let Ok(path) = filesystem.resolve(
            &guest_path,
            crate::external_storage::ExternalStorageAccess::Write,
            &self.external_storage_policy,
        ) {
            let _ = path.mkdir_all();
        }

        Some(guest_path)
    }

    fn try_create_absolute_database_parent(&self, guest_path: &str) {
        let Some((parent, _)) = guest_path.rsplit_once('/') else {
            return;
        };
        let parent = if parent.is_empty() { "/" } else { parent };
        let Some(filesystem) = self.guest_filesystem.as_ref() else {
            return;
        };
        let Ok(parent) = filesystem.resolve(
            parent,
            crate::external_storage::ExternalStorageAccess::Write,
            &self.external_storage_policy,
        ) else {
            return;
        };
        if !parent
            .metadata()
            .is_ok_and(|metadata| metadata.kind == crate::capability_fs::MetadataKind::Directory)
        {
            let _ = parent.mkdir();
        }
    }
}

fn context_receiver(invocation: &DexInvocation) -> Option<&DexValue> {
    if invocation.arguments.len() != 1 && invocation.arguments.len() != 2 {
        return None;
    }
    let context = invocation.arguments.first()?;
    dex_value_is_object_like(context).then_some(context)
}
