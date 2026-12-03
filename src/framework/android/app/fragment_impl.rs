use crate::framework::prelude::*;

impl dyn FrameworkVm + '_ {
    // cite: androidx FragmentManager.java#moveToState
    // cite: androidx FragmentStateManager.java#createView
    // cite: frameworks-base FragmentManager.java#popBackStackImmediate, getBackStackEntryCount
    pub(crate) fn run_pending_fragment(&self, depth: usize) -> Result<i32> {
        let (fragment, container_id, tag, back_stack_name) = {
            let mut app = self.framework().app.borrow_mut();
            (
                app.pending_fragment.take(),
                app.pending_fragment_container_id.take(),
                app.pending_fragment_tag.take(),
                app.pending_fragment_back_stack.take(),
            )
        };
        let Some(fragment) = fragment else {
            return Ok(0);
        };
        let Some(class_descriptor) = value_class_descriptor(&fragment).map(str::to_owned) else {
            return Ok(0);
        };

        let container_view = container_id.and_then(|id| {
            self.active_activity_receiver()
                .and_then(|activity| self.find_registered_view_by_id(&activity, id))
                .or_else(|| self.find_view_in_subtree(&decor_view_reference(), id, 0))
        });

        let previous_children = container_view
            .as_ref()
            .map(|container| self.view_group_child_snapshot(container))
            .unwrap_or_default();
        let previous_fragment = container_id.and_then(|id| {
            self.framework()
                .app
                .borrow()
                .active_container_fragments
                .get(&id)
                .cloned()
        });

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

        let mut committed_id = 0;
        let mut notify_back_stack = false;
        {
            let mut app = self.framework().app.borrow_mut();
            if let Some(id) = container_id {
                app.active_container_fragments.insert(id, fragment.clone());
            }
            if let Some(tag_name) = tag {
                app.tagged_fragments.insert(tag_name, fragment.clone());
            }
            if let Some(entry_name) = back_stack_name {
                committed_id = app.next_fragment_back_stack_id;
                app.next_fragment_back_stack_id += 1;
                app.fragment_back_stack
                    .push(crate::framework::state::FragmentBackStackEntry {
                        id: committed_id,
                        name: entry_name,
                        container_id,
                        added_fragment: fragment,
                        previous_fragment,
                        previous_children,
                    });
                notify_back_stack = true;
            }
        }
        if notify_back_stack {
            self.notify_fragment_back_stack_changed(depth)?;
        }
        self.framework().view.borrow_mut().request_draw_traversal();
        Ok(committed_id)
    }

    // cite: frameworks-base FragmentManager.java#popBackStackImmediate
    pub(crate) fn pop_fragment_back_stack_immediate(&self, depth: usize) -> Result<bool> {
        let entry = self.framework().app.borrow_mut().fragment_back_stack.pop();
        let Some(entry) = entry else {
            return Ok(false);
        };
        self.apply_popped_fragment_entry(entry, depth)?;
        self.notify_fragment_back_stack_changed(depth)?;
        Ok(true)
    }

    // cite: frameworks-base FragmentManager.java#popBackStackImmediate
    pub(crate) fn pop_fragment_back_stack_by_name(
        &self,
        name: Option<&str>,
        flags: i32,
        depth: usize,
    ) -> Result<bool> {
        const POP_BACK_STACK_INCLUSIVE: i32 = 1;
        let to_pop = {
            let mut app = self.framework().app.borrow_mut();
            if app.fragment_back_stack.is_empty() {
                return Ok(false);
            }
            let target_len = match name {
                None => {
                    if (flags & POP_BACK_STACK_INCLUSIVE) != 0 {
                        0
                    } else {
                        app.fragment_back_stack.len().saturating_sub(1)
                    }
                }
                Some(target_name) => {
                    let Some(pos) = app
                        .fragment_back_stack
                        .iter()
                        .rposition(|e| e.name.as_deref() == Some(target_name))
                    else {
                        return Ok(false);
                    };
                    if (flags & POP_BACK_STACK_INCLUSIVE) != 0 {
                        pos
                    } else {
                        pos + 1
                    }
                }
            };
            if target_len >= app.fragment_back_stack.len() {
                return Ok(false);
            }
            let mut popped: Vec<_> = app.fragment_back_stack.drain(target_len..).collect();
            popped.reverse();
            popped
        };
        if to_pop.is_empty() {
            return Ok(false);
        }
        for entry in to_pop {
            self.apply_popped_fragment_entry(entry, depth)?;
        }
        self.notify_fragment_back_stack_changed(depth)?;
        Ok(true)
    }

    // cite: frameworks-base FragmentManager.java#popBackStackImmediate
    pub(crate) fn pop_fragment_back_stack_by_id(
        &self,
        id: i32,
        flags: i32,
        depth: usize,
    ) -> Result<bool> {
        const POP_BACK_STACK_INCLUSIVE: i32 = 1;
        let to_pop = {
            let mut app = self.framework().app.borrow_mut();
            let Some(pos) = app.fragment_back_stack.iter().rposition(|e| e.id == id) else {
                return Ok(false);
            };
            let target_len = if (flags & POP_BACK_STACK_INCLUSIVE) != 0 {
                pos
            } else {
                pos + 1
            };
            if target_len >= app.fragment_back_stack.len() {
                return Ok(false);
            }
            let mut popped: Vec<_> = app.fragment_back_stack.drain(target_len..).collect();
            popped.reverse();
            popped
        };
        if to_pop.is_empty() {
            return Ok(false);
        }
        for entry in to_pop {
            self.apply_popped_fragment_entry(entry, depth)?;
        }
        self.notify_fragment_back_stack_changed(depth)?;
        Ok(true)
    }

    fn apply_popped_fragment_entry(
        &self,
        entry: crate::framework::state::FragmentBackStackEntry,
        depth: usize,
    ) -> Result<()> {
        if let Some(desc) = value_class_descriptor(&entry.added_fragment).map(str::to_owned) {
            for name in ["onPause", "onStop", "onDestroyView", "onDestroy"] {
                self.invoke_fragment_void_lifecycle(
                    &entry.added_fragment,
                    &desc,
                    name,
                    crate::dex::DexProto {
                        shorty: "V".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: Vec::new(),
                    },
                    vec![entry.added_fragment.clone()],
                    depth,
                )?;
            }
        }
        self.write_stored_instance_field(
            &entry.added_fragment,
            &fragment_added_field(),
            DexValue::Int(0),
        );

        if let Some(container_id) = entry.container_id {
            let container_view = self
                .active_activity_receiver()
                .and_then(|activity| self.find_registered_view_by_id(&activity, container_id))
                .or_else(|| self.find_view_in_subtree(&decor_view_reference(), container_id, 0));
            if let Some(container) = container_view {
                self.clear_view_group_children(&container);
                for child in &entry.previous_children {
                    self.append_view_child(&container, child);
                }
            }
            let mut app = self.framework().app.borrow_mut();
            if let Some(prev) = entry.previous_fragment.clone() {
                app.active_container_fragments.insert(container_id, prev);
            } else {
                app.active_container_fragments.remove(&container_id);
            }
        }

        if let Some(prev) = entry.previous_fragment {
            if let Some(desc) = value_class_descriptor(&prev).map(str::to_owned) {
                self.invoke_fragment_void_lifecycle(
                    &prev,
                    &desc,
                    "onResume",
                    crate::dex::DexProto {
                        shorty: "V".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: Vec::new(),
                    },
                    vec![prev.clone()],
                    depth,
                )?;
            }
        }

        self.framework().view.borrow_mut().request_draw_traversal();
        Ok(())
    }

    fn notify_fragment_back_stack_changed(&self, depth: usize) -> Result<()> {
        let listeners = self
            .framework()
            .app
            .borrow()
            .fragment_back_stack_listeners
            .clone();
        for listener in listeners {
            if !dex_value_is_object_like(&listener) {
                continue;
            }
            let Some(desc) = value_class_descriptor(&listener) else {
                continue;
            };
            let method = DexMethodId {
                class_descriptor: desc.to_owned(),
                name: "onBackStackChanged".to_owned(),
                proto: crate::dex::DexProto {
                    shorty: "V".to_owned(),
                    return_type: "V".to_owned(),
                    parameters: Vec::new(),
                },
            };
            if let Some(resolved) = self.resolve_exact_method_in_class_hierarchy(desc, &method)? {
                let _ = self.execute_method(None, &resolved, Some(&[listener]), depth + 1)?;
            }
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
            // cite: androidx FragmentHostCallback.kt#fragmentManager
            if let Some(manager) = self
                .read_stored_instance_field(&host, &host_callback_fragment_manager_field())
                .or_else(|| {
                    self.read_stored_instance_field(
                        &host,
                        &host_callback_kotlin_fragment_manager_field(),
                    )
                })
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

// cite: androidx FragmentHostCallback.kt#fragmentManager
fn host_callback_kotlin_fragment_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "fragmentManager".to_owned(),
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
