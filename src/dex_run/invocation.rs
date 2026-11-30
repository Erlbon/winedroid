use super::*;

impl DexRunInvocationHandler<'_> {
    pub(super) fn invoke_supported(
        &mut self,
        invocation: DexInvocation,
    ) -> Result<DexInvocationResult> {
        let method = self
            .program
            .method_id(self.current_dex_file_index, invocation.method_index)?;

        trace_invocation(self.depth, &invocation, &method);
        let records_menu_inflate = is_menu_inflater_inflate_method(&method);
        if records_menu_inflate {
            self.program.fw().record_menu_inflate(&invocation)?;
            if self.program.resolve_exact_method(&method)?.is_none() {
                self.program.fw().sync_inflated_menu_items(&invocation)?;
                return Ok(DexInvocationResult::Void);
            }
        }
        if records_content_view_method(&method) {
            self.program
                .fw()
                .record_content_view_argument(&invocation, 1);
        }

        let direct_kind = matches!(
            invocation.kind,
            DexInvokeKind::Static | DexInvokeKind::Direct
        );
        let method_key = method_cache_key(self.current_dex_file_index, invocation.method_index);
        if direct_kind {
            let cached = self
                .program
                .caches
                .borrow()
                .direct_resolved_methods
                .get(&method_key)
                .cloned();
            if let Some(resolved) = cached {
                if let Some(Some(arg_index)) = self
                    .program
                    .caches
                    .borrow()
                    .null_assert_args
                    .get(&method_key)
                    .copied()
                {
                    if null_assert_shortcut_applies(&invocation, &resolved, arg_index)? {
                        return Ok(DexInvocationResult::Void);
                    }
                }
                if let Some(result) = self.invoke_resolved_intrinsic(&resolved, &invocation)? {
                    if records_menu_inflate {
                        self.program.fw().sync_inflated_menu_items(&invocation)?;
                    }
                    return Ok(result);
                }
                let result = self.program.execute_method(
                    None,
                    &resolved,
                    Some(&invocation.arguments),
                    self.depth + 1,
                )?;
                if records_menu_inflate {
                    self.program.fw().sync_inflated_menu_items(&invocation)?;
                }
                return Ok(invocation_result_from_execution(result));
            }
        }
        if !direct_kind {
            let cached =
                object_receiver_dispatch_descriptor(&invocation).and_then(|receiver_descriptor| {
                    self.program
                        .caches
                        .borrow()
                        .virtual_resolved_methods
                        .get(&method_key)
                        .and_then(|by_receiver| by_receiver.get(receiver_descriptor))
                        .cloned()
                });
            if let Some(resolved) = cached {
                if let Some(result) = self.invoke_resolved_intrinsic(&resolved, &invocation)? {
                    if records_menu_inflate {
                        self.program.fw().sync_inflated_menu_items(&invocation)?;
                    }
                    return Ok(result);
                }
                let result = self.program.execute_method(
                    None,
                    &resolved,
                    Some(&invocation.arguments),
                    self.depth + 1,
                )?;
                if records_menu_inflate {
                    self.program.fw().sync_inflated_menu_items(&invocation)?;
                }
                return Ok(invocation_result_from_execution(result));
            }
        }

        let proto_descriptor = self
            .program
            .method_proto_descriptor(self.current_dex_file_index, invocation.method_index)?;
        let proto_descriptor: &str = &proto_descriptor;

        if let Some(result) = self.program.fw().dispatch_pre_virtual_framework_method(
            &method,
            proto_descriptor,
            &invocation,
            self.depth,
        )? {
            return Ok(invocation_result_from_execution(result));
        }

        if java_lang_object_virtual_method(&method) {
            if let Some(result) =
                self.invoke_receiver_dispatched_method(&method, &invocation, records_menu_inflate)?
            {
                return Ok(result);
            }
        }

        if java_collection_interface_method(&method) {
            if let Some(result) =
                self.invoke_receiver_dispatched_method(&method, &invocation, records_menu_inflate)?
            {
                return Ok(result);
            }
        }

        if view_group_should_delay_child_pressed_state_method(&method)
            && matches!(
                invocation.kind,
                DexInvokeKind::Virtual | DexInvokeKind::Interface
            )
        {
            // cite: art interpreter_common.h#DoInvoke, FindMethodToCall
            if let Some(result) =
                self.invoke_receiver_dispatched_method(&method, &invocation, records_menu_inflate)?
            {
                return Ok(result);
            }

            let receiver_descriptor =
                receiver_dispatch_descriptor(&invocation).ok_or_else(|| {
                    WinedroidError::new(
                        "ViewGroup.shouldDelayChildPressedState requires an object-backed receiver",
                    )
                })?;
            if let Some(result) = self.program.invoke_builtin_method_from_class_hierarchy(
                receiver_descriptor,
                &method,
                &invocation,
            )? {
                return Ok(invocation_result_from_execution(result));
            }

            return Err(WinedroidError::new(format!(
                "ViewGroup.shouldDelayChildPressedState is not implemented for the receiver hierarchy\nreceiver: {receiver_descriptor}\nnext missing primitive: ViewGroup.shouldDelayChildPressedState receiver dispatch"
            )));
        }

        if let Some(result) = self.program.fw().dispatch_post_virtual_framework_method(
            &method,
            proto_descriptor,
            &invocation,
            self.depth,
        )? {
            return Ok(invocation_result_from_execution(result));
        }

        let known_direct_code = direct_kind
            && self
                .program
                .caches
                .borrow()
                .direct_code_methods
                .contains(&method_key);
        let known_virtual_code = !direct_kind
            && object_receiver_dispatch_descriptor(&invocation).is_some_and(|receiver_class| {
                self.program
                    .caches
                    .borrow()
                    .virtual_code_methods
                    .get(&method_key)
                    .is_some_and(|classes| classes.contains(receiver_class))
            });
        if !known_direct_code && !known_virtual_code {
            if let Some(result) = self.program.invoke_registered_framework_method(
                &method,
                Some(&invocation),
                self.depth,
                self.current_class_descriptor.as_deref(),
            )? {
                return Ok(invocation_result_from_execution(result));
            }
            if let Some(result) = self.program.invoke_builtin_method_hinted(
                Some(Rc::as_ptr(&method) as usize),
                &method,
                Some(&invocation),
            ) {
                return Ok(invocation_result_from_execution(result));
            }
        }

        // cite: libcore AnnotationFactory.java#invoke
        if let Some(value) = self
            .program
            .fw()
            .annotation_element_value(&method, &invocation)
        {
            return Ok(DexInvocationResult::Value(value));
        }

        if let Some(result) =
            self.invoke_receiver_dispatched_method(&method, &invocation, records_menu_inflate)?
        {
            if let Some(receiver_class) = object_receiver_dispatch_descriptor(&invocation) {
                self.program
                    .caches
                    .borrow_mut()
                    .virtual_code_methods
                    .entry(method_key)
                    .or_default()
                    .insert(receiver_class.to_owned());
            }
            return Ok(result);
        }

        if let Some(resolved) = self.program.resolve_exact_method(&method)? {
            if direct_kind && resolved.encoded_method.code_offset != 0 {
                let null_assert = self
                    .program
                    .code_item(&resolved)
                    .ok()
                    .and_then(|code| detect_null_assert_arg(self.program, &resolved, &code));
                let mut caches = self.program.caches.borrow_mut();
                caches.direct_code_methods.insert(method_key);
                caches
                    .direct_resolved_methods
                    .insert(method_key, resolved.clone());
                caches.null_assert_args.insert(method_key, null_assert);
            }
            if let Some(result) = self.invoke_resolved_intrinsic(&resolved, &invocation)? {
                if records_menu_inflate {
                    self.program.fw().sync_inflated_menu_items(&invocation)?;
                }
                return Ok(result);
            }
            let result = self.program.execute_method(
                None,
                &resolved,
                Some(&invocation.arguments),
                self.depth + 1,
            )?;
            if records_menu_inflate {
                self.program.fw().sync_inflated_menu_items(&invocation)?;
            }
            return Ok(invocation_result_from_execution(result));
        }

        if invocation.kind == DexInvokeKind::Super {
            // cite: art class.cc#FindClassMethodWithSignature
            if let Some(resolved) = self
                .program
                .resolve_exact_method_in_class_hierarchy(&method.class_descriptor, &method)?
            {
                if let Some(result) = self.invoke_resolved_intrinsic(&resolved, &invocation)? {
                    if records_menu_inflate {
                        self.program.fw().sync_inflated_menu_items(&invocation)?;
                    }
                    return Ok(result);
                }
                let result = self.program.execute_method(
                    None,
                    &resolved,
                    Some(&invocation.arguments),
                    self.depth + 1,
                )?;
                if records_menu_inflate {
                    self.program.fw().sync_inflated_menu_items(&invocation)?;
                }
                return Ok(invocation_result_from_execution(result));
            }
        }

        if let Some(result) = self.program.invoke_builtin_method_in_hierarchy_at_depth(
            &method,
            &invocation,
            self.depth,
            self.current_class_descriptor.as_deref(),
        )? {
            return Ok(invocation_result_from_execution(result));
        }

        if let Some(result) = self.program.fw().dispatch_fallback_framework_method(
            &method,
            &invocation,
            self.depth,
        )? {
            return Ok(invocation_result_from_execution(result));
        }

        Err(WinedroidError::new(format!(
            "DEX invocation not implemented\nkind: {}\nmethod: {}.{}\nargument registers: {}\nnext missing primitive: method {}.{}",
            invocation.instruction_name(),
            method.class_descriptor,
            method.display_signature(),
            argument_registers_display(&invocation.argument_registers),
            method.class_descriptor,
            method.display_signature()
        )))
    }
    pub(super) fn invoke_supported_from_frame(
        &mut self,
        invocation: DexInvocationFrame<'_>,
    ) -> Result<DexInvocationResult> {
        if cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") || method_trace_prefixes().is_some() {
            return self.invoke(invocation.materialize()?);
        }

        let method_key = method_cache_key(self.current_dex_file_index, invocation.method_index());
        if matches!(
            invocation.kind(),
            DexInvokeKind::Static | DexInvokeKind::Direct
        ) {
            let cached = self
                .program
                .caches
                .borrow()
                .direct_resolved_methods
                .get(&method_key)
                .cloned();
            if let Some(resolved) = cached {
                if resolved.encoded_method.code_offset == 0 {
                    return self.invoke(invocation.materialize()?);
                }
                if is_menu_inflater_inflate_method(&resolved.method)
                    || records_content_view_method(&resolved.method)
                {
                    return self.invoke(invocation.materialize()?);
                }
                if let Some(Some(arg_index)) = self
                    .program
                    .caches
                    .borrow()
                    .null_assert_args
                    .get(&method_key)
                    .copied()
                {
                    if null_assert_shortcut_applies(&invocation, &resolved, arg_index)? {
                        return Ok(DexInvocationResult::Void);
                    }
                }
                if let Some(intrinsic) = self.program.method_intrinsic(&resolved)? {
                    if let Some(result) = self.invoke_resolved_intrinsic_from_frame(
                        &resolved,
                        intrinsic,
                        &invocation,
                    )? {
                        return Ok(result);
                    }
                    return self.invoke(invocation.materialize()?);
                }
                let result = self.program.execute_method_from_invocation_frame(
                    &resolved,
                    &invocation,
                    self.depth + 1,
                )?;
                return Ok(invocation_result_from_execution(result));
            }
        }

        if matches!(
            invocation.kind(),
            DexInvokeKind::Virtual | DexInvokeKind::Interface
        ) {
            let cached =
                invocation
                    .object_argument_class_descriptor(0)?
                    .and_then(|receiver_descriptor| {
                        self.program
                            .caches
                            .borrow()
                            .virtual_resolved_methods
                            .get(&method_key)
                            .and_then(|by_receiver| by_receiver.get(receiver_descriptor))
                            .cloned()
                    });
            if let Some(resolved) = cached {
                if resolved.encoded_method.code_offset == 0 {
                    return self.invoke(invocation.materialize()?);
                }
                if is_menu_inflater_inflate_method(&resolved.method)
                    || records_content_view_method(&resolved.method)
                {
                    return self.invoke(invocation.materialize()?);
                }
                if let Some(intrinsic) = self.program.method_intrinsic(&resolved)? {
                    if let Some(result) = self.invoke_resolved_intrinsic_from_frame(
                        &resolved,
                        intrinsic,
                        &invocation,
                    )? {
                        return Ok(result);
                    }
                    return self.invoke(invocation.materialize()?);
                }
                let result = self.program.execute_method_from_invocation_frame(
                    &resolved,
                    &invocation,
                    self.depth + 1,
                )?;
                return Ok(invocation_result_from_execution(result));
            }
        }

        if let Some(result) = invoke_uncached_code_from_frame(self, &invocation, method_key)? {
            return Ok(result);
        }

        match self
            .program
            .fast_builtin_for_method(self.current_dex_file_index, invocation.method_index())?
        {
            fast_builtins::CachedFastBuiltin::NoopVoid => {
                return Ok(DexInvocationResult::Void);
            }
            fast_builtins::CachedFastBuiltin::Func(func) => {
                if let Some(result) = func(
                    self,
                    invocation.frame(),
                    invocation.argument_registers(),
                    invocation.kind(),
                )? {
                    return Ok(result);
                }
            }
            fast_builtins::CachedFastBuiltin::None => {}
        }

        self.invoke(invocation.materialize()?)
    }
}
