use crate::framework::prelude::*;

impl dyn FrameworkVm + '_ {
    // cite: androidx FragmentManager.java#moveToState
    // cite: androidx FragmentStateManager.java#createView
    pub(crate) fn run_pending_fragment(&self, depth: usize) -> Result<()> {
        let (fragment, container_id) = {
            let mut app = self.framework().app.borrow_mut();
            (
                app.pending_fragment.take(),
                app.pending_fragment_container_id.take(),
            )
        };
        let Some(fragment) = fragment else {
            return Ok(());
        };
        let Some(class_descriptor) = value_class_descriptor(&fragment).map(str::to_owned) else {
            return Ok(());
        };

        self.attach_pending_fragment_to_active_host(&fragment);
        self.write_stored_instance_field(&fragment, &fragment_added_field(), DexValue::Int(1));

        self.invoke_fragment_void_lifecycle(
            &fragment,
            &class_descriptor,
            "onCreate",
            crate::dex::DexProto {
                shorty: "VL".to_owned(),
                return_type: "V".to_owned(),
                parameters: vec!["Landroid/os/Bundle;".to_owned()],
            },
            vec![fragment.clone(), DexValue::Null],
            depth,
        )?;

        let container_view = container_id.and_then(|id| {
            self.active_activity_receiver()
                .and_then(|activity| self.find_registered_view_by_id(&activity, id))
                .or_else(|| self.find_view_in_subtree(&decor_view_reference(), id, 0))
        });

        let on_create_view = DexMethodId {
            class_descriptor: class_descriptor.clone(),
            name: "onCreateView".to_owned(),
            proto: crate::dex::DexProto {
                shorty: "LLLL".to_owned(),
                return_type: "Landroid/view/View;".to_owned(),
                parameters: vec![
                    "Landroid/view/LayoutInflater;".to_owned(),
                    "Landroid/view/ViewGroup;".to_owned(),
                    "Landroid/os/Bundle;".to_owned(),
                ],
            },
        };
        if let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(&class_descriptor, &on_create_view)?
        {
            let inflater =
                DexValue::Reference(std::rc::Rc::from("Landroid/view/LayoutInflater;.bootstrap"));
            let container_arg = container_view.clone().unwrap_or(DexValue::Null);
            let result = self.execute_method(
                None,
                &resolved,
                Some(&[fragment.clone(), inflater, container_arg, DexValue::Null]),
                depth + 1,
            )?;
            let created_view = match result {
                DexExecutionResult::Value(value) if dex_value_is_object_like(&value) => Some(value),
                DexExecutionResult::Value(DexValue::Null) | DexExecutionResult::Void => None,
                DexExecutionResult::Parked(execution) => {
                    self.discard_parked_execution(&execution);
                    return Err(WinedroidError::new(format!(
                        "Fragment.onCreateView parked without a guest-thread scheduler\nclass: {class_descriptor}"
                    )));
                }
                other => {
                    return Err(WinedroidError::new(format!(
                        "Fragment.onCreateView did not complete normally\nclass: {class_descriptor}\nresult: {other}"
                    )));
                }
            };
            if let Some(fragment_view) = created_view {
                self.write_stored_instance_field(
                    &fragment,
                    &fragment_view_field(),
                    fragment_view.clone(),
                );
                if let Some(container) = &container_view {
                    self.clear_view_group_children(container);
                    self.append_view_child(container, &fragment_view);
                }
                self.invoke_fragment_void_lifecycle(
                    &fragment,
                    &class_descriptor,
                    "onViewCreated",
                    crate::dex::DexProto {
                        shorty: "VLL".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: vec![
                            "Landroid/view/View;".to_owned(),
                            "Landroid/os/Bundle;".to_owned(),
                        ],
                    },
                    vec![fragment.clone(), fragment_view, DexValue::Null],
                    depth,
                )?;
            }
        }

        for name in ["onStart", "onResume"] {
            self.invoke_fragment_void_lifecycle(
                &fragment,
                &class_descriptor,
                name,
                crate::dex::DexProto {
                    shorty: "V".to_owned(),
                    return_type: "V".to_owned(),
                    parameters: Vec::new(),
                },
                vec![fragment.clone()],
                depth,
            )?;
        }

        Ok(())
    }

    fn invoke_fragment_void_lifecycle(
        &self,
        fragment: &DexValue,
        class_descriptor: &str,
        name: &str,
        proto: crate::dex::DexProto,
        arguments: Vec<DexValue>,
        depth: usize,
    ) -> Result<()> {
        let method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: name.to_owned(),
            proto,
        };
        let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
        else {
            let _ = fragment;
            return Ok(());
        };
        let result = self.execute_method(None, &resolved, Some(&arguments), depth + 1)?;
        match result {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "Fragment lifecycle method parked without a guest-thread scheduler\nclass: {class_descriptor}\nmethod: {name}"
                )))
            }
            result => Err(WinedroidError::new(format!(
                "Fragment lifecycle method did not complete normally\nclass: {class_descriptor}\nmethod: {name}\nresult: {result}"
            ))),
        }
    }

    fn attach_pending_fragment_to_active_host(&self, fragment: &DexValue) {
        // cite: androidx FragmentStateManager.java#attach
        // cite: androidx Fragment.java#performAttach
        let Some(host) = self.active_activity_fragment_host() else {
            return;
        };

        if self
            .read_stored_instance_field(fragment, &fragment_host_field())
            .is_none()
        {
            self.write_stored_instance_field(fragment, &fragment_host_field(), host.clone());
        }

        if self
            .read_stored_instance_field(fragment, &fragment_manager_field())
            .is_none()
        {
            if let Some(manager) =
                self.read_stored_instance_field(&host, &host_callback_fragment_manager_field())
            {
                self.write_stored_instance_field(fragment, &fragment_manager_field(), manager);
            }
        }

        // cite: androidx FragmentManager.java#attachController
        if let Some(child_manager) =
            self.read_stored_instance_field(fragment, &fragment_child_manager_field())
        {
            if dex_value_is_object_like(&child_manager)
                && self
                    .read_stored_instance_field(&child_manager, &fragment_manager_host_field())
                    .is_none()
            {
                self.write_stored_instance_field(
                    &child_manager,
                    &fragment_manager_host_field(),
                    host,
                );
            }
        }
    }

    fn active_activity_fragment_host(&self) -> Option<DexValue> {
        let activity = self.active_activity_receiver()?;
        let controller =
            self.read_stored_instance_field(&activity, &activity_fragment_controller_field())?;
        let host = self.read_stored_instance_field(&controller, &controller_host_field())?;
        if !dex_value_is_object_like(&host) {
            return None;
        }

        Some(host)
    }
}

fn fragment_host_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        name: "mHost".to_owned(),
    }
}

fn fragment_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "mFragmentManager".to_owned(),
    }
}

fn activity_fragment_controller_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentActivity;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentController;".to_owned(),
        name: "mFragments".to_owned(),
    }
}

fn controller_host_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentController;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        name: "mHost".to_owned(),
    }
}

fn host_callback_fragment_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "mFragmentManager".to_owned(),
    }
}

fn fragment_child_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "mChildFragmentManager".to_owned(),
    }
}

fn fragment_manager_host_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        name: "mHost".to_owned(),
    }
}

fn fragment_view_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroid/view/View;".to_owned(),
        name: "mView".to_owned(),
    }
}

fn fragment_added_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Z".to_owned(),
        name: "mAdded".to_owned(),
    }
}
