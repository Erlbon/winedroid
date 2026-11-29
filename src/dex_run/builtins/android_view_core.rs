use super::super::*;

impl DexProgram {
    pub(super) fn invoke_android_view_core_builtin(
        &self,
        method: &DexMethodId,
        invocation: Option<&DexInvocation>,
    ) -> Option<DexExecutionResult> {
        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "transformMatrixToGlobal" | "transformMatrixToLocal"
            )
            && method.proto.descriptor_is("(Landroid/graphics/Matrix;)V")
        {
            let invocation = invocation?;
            self.view_transform_matrix(invocation, &method.name)?;

            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Landroid/view/ViewOutlineProvider;", "<init>", "()V") {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setTag"
            && method.proto.descriptor_is("(ILjava/lang/Object;)V")
        {
            let invocation = invocation?;
            self.write_view_tag(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setTag"
            && method.proto.descriptor_is("(Ljava/lang/Object;)V")
        {
            let invocation = invocation?;
            self.write_default_view_tag(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getTag"
            && method.proto.descriptor_is("(I)Ljava/lang/Object;")
        {
            let invocation = invocation?;
            let value = self.read_view_tag(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getTag"
            && method.proto.descriptor_is("()Ljava/lang/Object;")
        {
            let invocation = invocation?;
            let value = self.read_default_view_tag(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        // cite: frameworks-base ViewParent.java#getParent
        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/View;" | "Landroid/view/ViewParent;"
        ) && method.name == "getParent"
            && method.proto.descriptor_is("()Landroid/view/ViewParent;")
        {
            let value = invocation
                .and_then(|invocation| self.read_view_parent(invocation))
                .unwrap_or(DexValue::Null);

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getDisplay"
            && method.proto.descriptor_is("()Landroid/view/Display;")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/view/Display;.bootstrap"),
            )));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isInEditMode"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Int(0));
        }

        // cite: frameworks-base ViewGroup.java#requestDisallowInterceptTouchEvent, FLAG_DISALLOW_INTERCEPT
        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/ViewParent;" | "Landroid/view/ViewGroup;"
        ) && method.name == "requestDisallowInterceptTouchEvent"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 2
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }
            let DexValue::Int(disallow) = invocation.arguments[1] else {
                return None;
            };
            self.write_stored_instance_field(
                &invocation.arguments[0],
                &DexFieldId {
                    class_descriptor: "Landroid/view/ViewGroup;".to_owned(),
                    type_descriptor: "Z".to_owned(),
                    name: "disallowIntercept".to_owned(),
                },
                DexValue::Int(i32::from(disallow != 0)),
            );

            return Some(DexExecutionResult::Void);
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/ViewParent;" | "Landroid/view/ViewGroup;"
        ) && method.name == "onDescendantInvalidated"
            && method
                .proto
                .descriptor_is("(Landroid/view/View;Landroid/view/View;)V")
        {
            let invocation = invocation?;
            self.view_parent_on_descendant_invalidated(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getRootView"
            && method.proto.descriptor_is("()Landroid/view/View;")
        {
            let invocation = invocation?;
            let value = self.read_view_root(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getRootWindowInsets"
            && method.proto.descriptor_is("()Landroid/view/WindowInsets;")
        {
            let invocation = invocation?;
            let value = self.view_root_window_insets(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getWindowInsetsController"
            && method
                .proto
                .descriptor_is("()Landroid/view/WindowInsetsController;")
        {
            let invocation = invocation?;
            let value = view_window_insets_controller(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        // cite: frameworks-base WindowOnBackInvokedDispatcher.java#registerOnBackInvokedCallback, registerOnBackInvokedCallbackUnchecked
        if method.class_descriptor == "Landroid/window/OnBackInvokedDispatcher;"
            && method.name == "registerOnBackInvokedCallback"
            && method
                .proto
                .descriptor_is("(ILandroid/window/OnBackInvokedCallback;)V")
        {
            let invocation = invocation?;
            self.register_on_back_invoked_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        // cite: frameworks-base WindowOnBackInvokedDispatcher.java#unregisterOnBackInvokedCallback
        if method.class_descriptor == "Landroid/window/OnBackInvokedDispatcher;"
            && method.name == "unregisterOnBackInvokedCallback"
            && method
                .proto
                .descriptor_is("(Landroid/window/OnBackInvokedCallback;)V")
        {
            let invocation = invocation?;
            self.unregister_on_back_invoked_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "findOnBackInvokedDispatcher"
            && method
                .proto
                .descriptor_is("()Landroid/window/OnBackInvokedDispatcher;")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/window/OnBackInvokedDispatcher;.bootstrap"),
            )));
        }

        if is_bootstrap_view_constructor_class(&method.class_descriptor)
            && matches!(
                method.name.as_str(),
                "onAttachedToWindow" | "onDetachedFromWindow"
            )
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getHandler"
            && method.proto.descriptor_is("()Landroid/os/Handler;")
        {
            let invocation = invocation?;
            let value = self.view_handler(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getViewTreeObserver"
            && method
                .proto
                .descriptor_is("()Landroid/view/ViewTreeObserver;")
        {
            let invocation = invocation?;
            let value = view_tree_observer_reference(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "addOnAttachStateChangeListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnAttachStateChangeListener;)V")
        {
            let invocation = invocation?;
            self.add_view_attach_state_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "removeOnAttachStateChangeListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnAttachStateChangeListener;)V")
        {
            let invocation = invocation?;
            self.remove_view_attach_state_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isAttachedToWindow"
            && method.proto.descriptor_is("()Z")
        {
            let value = invocation
                .and_then(|invocation| self.view_is_attached_to_window(invocation))
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isHardwareAccelerated"
            && method.proto.descriptor_is("()Z")
        {
            let value = invocation
                .and_then(|invocation| self.view_is_hardware_accelerated(invocation))
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "hasWindowFocus"
            && method.proto.descriptor_is("()Z")
        {
            let value = invocation
                .and_then(|invocation| self.view_has_window_focus(invocation))
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View$MeasureSpec;"
            && method.name == "makeMeasureSpec"
            && method.proto.descriptor_is("(II)I")
        {
            let invocation = invocation?;
            let value = measure_spec_make(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View$MeasureSpec;"
            && matches!(method.name.as_str(), "getMode" | "getSize")
            && method.proto.descriptor_is("(I)I")
        {
            let invocation = invocation?;
            let value = measure_spec_part(invocation, &method.name)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "layout"
            && method.proto.descriptor_is("(IIII)V")
        {
            let invocation = invocation?;
            self.write_view_layout(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "setLeft" | "setTop" | "setRight" | "setBottom"
            )
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_bound(invocation, &method.name)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setMeasuredDimension"
            && method.proto.descriptor_is("(II)V")
        {
            let invocation = invocation?;
            self.write_view_set_measured_dimension(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "onMeasure"
            && method.proto.descriptor_is("(II)V")
        {
            let invocation = invocation?;
            self.write_view_measure(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/View;" | "Landroid/view/ViewGroup;"
        ) && method.name == "onLayout"
            && method.proto.descriptor_is("(ZIIII)V")
        {
            let invocation = invocation?;
            self.write_view_on_layout(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/View;" | "Landroid/view/ViewGroup;"
        ) && matches!(
            (method.name.as_str(), method.proto.descriptor().as_str()),
            ("draw", "(Landroid/graphics/Canvas;)V")
                | ("onDraw", "(Landroid/graphics/Canvas;)V")
                | ("dispatchDraw", "(Landroid/graphics/Canvas;)V")
        ) {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "invalidate"
            && method.proto.descriptor_is("()V")
        {
            let invocation = invocation?;
            self.write_view_invalidated(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "getMeasuredWidth" | "getMeasuredHeight"
            )
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_measured_dimension(invocation, &method.name)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "unscheduleDrawable"
            && method
                .proto
                .descriptor_is("(Landroid/graphics/drawable/Drawable;)V")
        {
            let invocation = invocation?;
            self.view_unschedule_drawable(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getResources"
            && method
                .proto
                .descriptor_is("()Landroid/content/res/Resources;")
        {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/content/res/Resources;.bootstrap"),
            )));
        }

        // cite: frameworks-base View.java#setForeground, mForegroundInfo
        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setForeground"
            && method
                .proto
                .descriptor_is("(Landroid/graphics/drawable/Drawable;)V")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 2
                || !dex_value_is_object_like(&invocation.arguments[0])
                || !matches!(invocation.arguments[1], DexValue::Null | DexValue::Int(0))
            {
                return None;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "setBackground" | "setBackgroundDrawable"
            )
            && method
                .proto
                .descriptor_is("(Landroid/graphics/drawable/Drawable;)V")
        {
            let invocation = invocation?;
            self.write_view_background(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setBackgroundColor"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_background_color(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        // cite: frameworks-base View.java#setMinimumWidth
        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setMinimumWidth"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field_and_request_layout(invocation, &view_minimum_width_field())?;

            return Some(DexExecutionResult::Void);
        }

        // cite: frameworks-base View.java#setMinimumHeight
        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setMinimumHeight"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field_and_request_layout(invocation, &view_minimum_height_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setBackgroundResource"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            let DexValue::Int(resource_id) = *invocation.arguments.get(1)? else {
                return None;
            };
            let background = if resource_id == 0 {
                DexValue::Null
            } else {
                self.drawable_resource_value(u32::from_ne_bytes(resource_id.to_ne_bytes()))
            };
            self.write_stored_instance_field(
                invocation.arguments.first()?,
                &view_background_field(),
                background,
            );

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getBackground"
            && method
                .proto
                .descriptor_is("()Landroid/graphics/drawable/Drawable;")
        {
            let invocation = invocation?;
            let value = self.read_view_background(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setBackgroundTintList"
            && method
                .proto
                .descriptor_is("(Landroid/content/res/ColorStateList;)V")
        {
            let invocation = invocation?;
            self.write_view_background_tint_list(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getBackgroundTintList"
            && method
                .proto
                .descriptor_is("()Landroid/content/res/ColorStateList;")
        {
            let invocation = invocation?;
            let value = self.read_view_background_tint_list(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setBackgroundTintMode"
            && method
                .proto
                .descriptor_is("(Landroid/graphics/PorterDuff$Mode;)V")
        {
            let invocation = invocation?;
            self.write_view_background_tint_mode(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getBackgroundTintMode"
            && method
                .proto
                .descriptor_is("()Landroid/graphics/PorterDuff$Mode;")
        {
            let invocation = invocation?;
            let value = self.read_view_background_tint_mode(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOutlineProvider"
            && method
                .proto
                .descriptor_is("(Landroid/view/ViewOutlineProvider;)V")
        {
            let invocation = invocation?;
            self.write_view_outline_provider(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getOutlineProvider"
            && method
                .proto
                .descriptor_is("()Landroid/view/ViewOutlineProvider;")
        {
            let invocation = invocation?;
            let value = self.read_view_outline_provider(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setContentDescription"
            && method.proto.descriptor_is("(Ljava/lang/CharSequence;)V")
        {
            let invocation = invocation?;
            self.write_view_content_description(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getContentDescription"
            && method.proto.descriptor_is("()Ljava/lang/CharSequence;")
        {
            let invocation = invocation?;
            let value = self.read_view_content_description(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setTooltipText"
            && method.proto.descriptor_is("(Ljava/lang/CharSequence;)V")
        {
            let invocation = invocation?;
            self.write_view_tooltip_text(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getTooltipText"
            && method.proto.descriptor_is("()Ljava/lang/CharSequence;")
        {
            let invocation = invocation?;
            let value = self.read_view_tooltip_text(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getContext"
            && method.proto.descriptor_is("()Landroid/content/Context;")
        {
            return Some(DexExecutionResult::Value(self.active_context_value()));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "getWindowToken" | "getApplicationWindowToken"
            )
            && method.proto.descriptor_is("()Landroid/os/IBinder;")
        {
            let invocation = invocation?;
            let value = view_window_token(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getAutofillId"
            && method
                .proto
                .descriptor_is("()Landroid/view/autofill/AutofillId;")
        {
            let invocation = invocation?;
            let value = self.view_autofill_id(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isLaidOut"
            && method.proto.descriptor_is("()Z")
        {
            let value = invocation
                .and_then(|invocation| self.read_view_is_laid_out(invocation))
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isShowingLayoutBounds"
            && method.proto.descriptor_is("()Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/View;" | "Landroid/widget/AbsListView;" | "Landroid/widget/ListView;"
        ) && method.name == "isInTouchMode"
            && method.proto.descriptor_is("()Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && is_view_dimension_getter(&method.name)
            && method.proto.descriptor_is("()I")
        {
            let value = invocation
                .and_then(|invocation| self.read_view_dimension(invocation, &method.name))
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "getLocationOnScreen" | "getLocationInWindow"
            )
            && method.proto.descriptor_is("([I)V")
        {
            let invocation = invocation?;
            self.write_view_location_into_array(invocation, method.name == "getLocationOnScreen")?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getWindowVisibleDisplayFrame"
            && method.proto.descriptor_is("(Landroid/graphics/Rect;)V")
        {
            let invocation = invocation?;
            self.write_view_window_visible_display_frame(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setPadding"
            && method.proto.descriptor_is("(IIII)V")
        {
            let invocation = invocation?;
            self.write_view_padding(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && is_view_padding_getter(&method.name)
            && method.proto.descriptor_is("()I")
        {
            let padding_name = match method.name.as_str() {
                "getPaddingLeft" => "paddingLeft",
                "getPaddingTop" => "paddingTop",
                "getPaddingRight" => "paddingRight",
                "getPaddingBottom" => "paddingBottom",
                _ => return None,
            };
            let value = invocation
                .and_then(|invocation| invocation.arguments.first())
                .and_then(|receiver| {
                    self.read_stored_instance_field(receiver, &view_padding_field(padding_name))
                })
                .and_then(|value| match value {
                    DexValue::Int(value) => Some(value),
                    _ => None,
                })
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOnApplyWindowInsetsListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnApplyWindowInsetsListener;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setWindowInsetsAnimationCallback"
            && method
                .proto
                .descriptor_is("(Landroid/view/WindowInsetsAnimation$Callback;)V")
        {
            let invocation = invocation?;
            self.write_view_window_insets_animation_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setViewTranslationCallback"
            && method
                .proto
                .descriptor_is("(Landroid/view/translation/ViewTranslationCallback;)V")
        {
            let invocation = invocation?;
            self.write_view_translation_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/WindowInsetsAnimation$Callback;"
            && method.name == "<init>"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(
                invocation,
                &window_insets_animation_callback_dispatch_mode_field(),
            )?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/WindowInsetsAnimation$Callback;"
            && method.name == "getDispatchMode"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_int_field(
                invocation,
                &window_insets_animation_callback_dispatch_mode_field(),
                0,
            )?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOnClickListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnClickListener;)V")
        {
            let invocation = invocation?;
            self.write_view_click_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOnLongClickListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnLongClickListener;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOnKeyListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnKeyListener;)V")
        {
            let invocation = invocation?;
            self.write_view_key_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOnTouchListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnTouchListener;)V")
        {
            let invocation = invocation?;
            self.write_view_touch_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOnDragListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnDragListener;)V")
        {
            let invocation = invocation?;
            self.write_view_drag_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "playSoundEffect"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 2 {
                return None;
            }
            if !dex_value_is_object_like(&invocation.arguments[0]) {
                return None;
            }
            if !matches!(invocation.arguments[1], DexValue::Int(_)) {
                return None;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View$AccessibilityDelegate;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/accessibility/AccessibilityNodeProvider;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setAccessibilityDelegate"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$AccessibilityDelegate;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "postOnAnimation"
            && method.proto.descriptor_is("(Ljava/lang/Runnable;)V")
        {
            let invocation = invocation?;
            self.post_view_runnable(invocation, Some(0))?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "post"
            && method.proto.descriptor_is("(Ljava/lang/Runnable;)Z")
        {
            let invocation = invocation?;
            let value = self.post_view_runnable(invocation, Some(0))?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "postDelayed"
            && method.proto.descriptor_is("(Ljava/lang/Runnable;J)Z")
        {
            let invocation = invocation?;
            let value = self.post_view_runnable(invocation, None)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "removeCallbacks"
            && method.proto.descriptor_is("(Ljava/lang/Runnable;)Z")
        {
            let invocation = invocation?;
            let value = self.remove_view_callbacks(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setVisibility"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_visibility(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getVisibility"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_visibility(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isShown"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.view_is_shown(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setSystemUiVisibility"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_system_ui_visibility(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getSystemUiVisibility"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_system_ui_visibility(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setLayoutParams"
            && method
                .proto
                .descriptor_is("(Landroid/view/ViewGroup$LayoutParams;)V")
        {
            let invocation = invocation?;
            self.write_view_layout_params(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getLayoutParams"
            && method
                .proto
                .descriptor_is("()Landroid/view/ViewGroup$LayoutParams;")
        {
            let invocation = invocation?;
            let value = self.read_view_layout_params(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "generateDefaultLayoutParams"
            && method
                .proto
                .descriptor_is("()Landroid/view/ViewGroup$LayoutParams;")
        {
            let value = self.generate_default_layout_params();

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "checkLayoutParams"
            && method
                .proto
                .descriptor_is("(Landroid/view/ViewGroup$LayoutParams;)Z")
        {
            let invocation = invocation?;
            let value = self.view_group_check_layout_params(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        // cite: frameworks-base RelativeLayout.java#LayoutParams
        // cite: frameworks-base LinearLayout.java#LayoutParams
        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/ViewGroup$LayoutParams;"
                | "Landroid/view/ViewGroup$MarginLayoutParams;"
                | "Landroid/widget/RelativeLayout$LayoutParams;"
                | "Landroid/widget/LinearLayout$LayoutParams;"
        ) && method.name == "<init>"
            && method.proto.descriptor_is("(II)V")
        {
            let invocation = invocation?;
            self.write_view_group_layout_params_size(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        // cite: frameworks-base LinearLayout.java#LayoutParams
        if method.class_descriptor == "Landroid/widget/LinearLayout$LayoutParams;"
            && method.name == "<init>"
            && method.proto.descriptor_is("(IIF)V")
        {
            let invocation = invocation?;
            self.write_linear_layout_params_size_and_weight(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup$MarginLayoutParams;"
            && method.name == "setMargins"
            && method.proto.descriptor_is("(IIII)V")
        {
            let invocation = invocation?;
            self.write_view_group_margin_layout_params_margins(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/RelativeLayout$LayoutParams;"
            && method.name == "addRule"
            && method.proto.descriptor_is("(II)V")
        {
            let invocation = invocation?;
            self.relative_layout_params_add_rule(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/LinearLayout;"
            && method.name == "setOrientation"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field_and_request_layout(
                invocation,
                &linear_layout_orientation_field(),
            )?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/LinearLayout;"
            && method.name == "setGravity"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field_and_request_layout(
                invocation,
                &linear_layout_gravity_field(),
            )?;

            return Some(DexExecutionResult::Void);
        }

        // cite: frameworks-base FrameLayout.java#setForegroundGravity
        if method.class_descriptor == "Landroid/widget/FrameLayout;"
            && method.name == "setForegroundGravity"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field_and_request_layout(
                invocation,
                &frame_layout_foreground_gravity_field(),
            )?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setFocusable"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_focusable_bool(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setFocusable"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_focusable_mode(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getFocusable"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_int_field(invocation, &view_focusable_mode_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setFocusableInTouchMode"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            let field = view_focus_field(&method.name)?;
            self.write_view_bool_field(invocation, &field)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(
                method.name.as_str(),
                "isFocusable" | "isFocusableInTouchMode"
            )
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let field = view_focus_field(&method.name)?;
            let value = self.read_view_bool_field(invocation, &field, 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setDefaultFocusHighlightEnabled"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_default_focus_highlight_enabled_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getDefaultFocusHighlightEnabled"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(
                invocation,
                &view_default_focus_highlight_enabled_field(),
                1,
            )?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && matches!(method.name.as_str(), "isFocused" | "hasFocus")
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(invocation, &view_focused_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setForceDarkAllowed"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_force_dark_allowed_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isForceDarkAllowed"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value =
                self.read_view_bool_field(invocation, &view_force_dark_allowed_field(), 1)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setOverScrollMode"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(invocation, &view_over_scroll_mode_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Landroid/view/View;", "setLayoutDirection", "(I)V") {
            let invocation = invocation?;
            self.write_view_layout_direction(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getOverScrollMode"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_int_field(invocation, &view_over_scroll_mode_field(), 1)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setKeepScreenOn"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_keep_screen_on_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getKeepScreenOn"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(invocation, &view_keep_screen_on_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.matches_builtin_signature("Landroid/view/View;", "setRequestedFrameRate", "(F)V")
        {
            let invocation = invocation?;
            self.write_view_requested_frame_rate(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Landroid/view/View;", "setAlpha", "(F)V") {
            let invocation = invocation?;
            self.write_view_render_node_float_property(
                invocation,
                &view_float_field("alpha"),
                &render_node_alpha_field(),
                1.0,
            )?;

            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Landroid/view/View;", "getAlpha", "()F") {
            let invocation = invocation?;
            let value = self.read_view_float_field(invocation, &view_float_field("alpha"), 1.0)?;

            return Some(DexExecutionResult::Value(DexValue::Float(value)));
        }

        if method.matches_builtin_signature("Landroid/view/View;", "setElevation", "(F)V") {
            let invocation = invocation?;
            self.write_view_render_node_float_property(
                invocation,
                &view_float_field("elevation"),
                &render_node_elevation_field(),
                0.0,
            )?;

            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Landroid/view/View;", "getElevation", "()F") {
            let invocation = invocation?;
            let value =
                self.read_view_float_field(invocation, &view_float_field("elevation"), 0.0)?;

            return Some(DexExecutionResult::Value(DexValue::Float(value)));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setImportantForAccessibility"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(invocation, &view_important_for_accessibility_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getImportantForAccessibility"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value =
                self.read_view_int_field(invocation, &view_important_for_accessibility_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setImportantForAutofill"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(invocation, &view_important_for_autofill_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getImportantForAutofill"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value =
                self.read_view_int_field(invocation, &view_important_for_autofill_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setImportantForContentCapture"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(invocation, &view_important_for_content_capture_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getImportantForContentCapture"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_int_field(
                invocation,
                &view_important_for_content_capture_field(),
                0,
            )?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getContentCaptureSession"
            && method
                .proto
                .descriptor_is("()Landroid/view/contentcapture/ContentCaptureSession;")
        {
            return Some(DexExecutionResult::Value(DexValue::Null));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setWillNotDraw"
            && method.proto.descriptor_is("(Z)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setEnabled"
            && method.proto.descriptor_is("(Z)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setClickable"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_clickable_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isClickable"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(invocation, &view_clickable_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setLongClickable"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_long_clickable_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isLongClickable"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(invocation, &view_long_clickable_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setScrollContainer"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_scroll_container_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isScrollContainer"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(invocation, &view_scroll_container_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setSaveFromParentEnabled"
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_bool_field(invocation, &view_save_from_parent_enabled_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setSystemGestureExclusionRects"
            && method.proto.descriptor_is("(Ljava/util/List;)V")
        {
            let invocation = invocation?;
            self.write_view_system_gesture_exclusion_rects(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isSaveFromParentEnabled"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value =
                self.read_view_bool_field(invocation, &view_save_from_parent_enabled_field(), 1)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "requestLayout"
            && method.proto.descriptor_is("()V")
        {
            if let Some(invocation) = invocation {
                self.write_view_layout_requested(invocation)?;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "requestApplyInsets"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "forceLayout"
            && method.proto.descriptor_is("()V")
        {
            if let Some(invocation) = invocation {
                self.write_view_layout_requested(invocation)?;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "isLayoutRequested"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value = self.read_view_bool_field(invocation, &view_layout_requested_field(), 0)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "awakenScrollBars"
            && method.proto.descriptor_is("()Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/View;" | "Landroid/view/ViewGroup;"
        ) && method.name == "requestFocus"
            && matches!(
                method.proto.descriptor().as_str(),
                "()Z" | "(I)Z" | "(ILandroid/graphics/Rect;)Z"
            )
        {
            let invocation = invocation?;
            let value = self.request_view_focus(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/View;" | "Landroid/view/ViewGroup;"
        ) && method.name == "clearFocus"
            && method.proto.descriptor_is("()V")
        {
            let invocation = invocation?;
            self.clear_view_focus(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "requestRectangleOnScreen"
            && method.proto.descriptor_is("(Landroid/graphics/Rect;Z)Z")
        {
            let invocation = invocation?;
            view_request_rectangle_on_screen(invocation)?;

            return Some(DexExecutionResult::Int(0));
        }

        // cite: frameworks-base View.java#requestRectangleOnScreen
        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "requestRectangleOnScreen"
            && method.proto.descriptor_is("(Landroid/graphics/Rect;)Z")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 2
                || !dex_value_is_object_like(&invocation.arguments[0])
                || !dex_value_is_object_like(&invocation.arguments[1])
            {
                return None;
            }

            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "findFocus"
            && method.proto.descriptor_is("()Landroid/view/View;")
        {
            return Some(DexExecutionResult::Value(DexValue::Null));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "focusableViewAvailable"
            && method.proto.descriptor_is("(Landroid/view/View;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        // cite: frameworks-base ViewGroup.java#shouldDelayChildPressedState
        if method.matches_builtin_signature(
            "Landroid/view/ViewGroup;",
            "shouldDelayChildPressedState",
            "()Z",
        ) {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Int(1));
        }

        // cite: frameworks-base FrameLayout.java#shouldDelayChildPressedState
        // cite: frameworks-base LinearLayout.java#shouldDelayChildPressedState
        // cite: frameworks-base RelativeLayout.java#shouldDelayChildPressedState
        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/widget/FrameLayout;"
                | "Landroid/widget/LinearLayout;"
                | "Landroid/widget/RelativeLayout;"
        ) && method.name == "shouldDelayChildPressedState"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Int(0));
        }

        // cite: frameworks-base ScrollView.java#shouldDelayChildPressedState
        // cite: frameworks-base HorizontalScrollView.java#shouldDelayChildPressedState
        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/widget/ScrollView;" | "Landroid/widget/HorizontalScrollView;"
        ) && method.name == "shouldDelayChildPressedState"
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Int(1));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "performHapticFeedback"
            && method.proto.descriptor_is("(I)Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "saveAttributeDataForStyleable"
            && method.proto.descriptor()
                == "(Landroid/content/Context;[ILandroid/util/AttributeSet;Landroid/content/res/TypedArray;II)V"
        {
            let invocation = invocation?;
            view_save_attribute_data_for_styleable(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "setId"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_id(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getId"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_id(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getUniqueDrawingId"
            && method.proto.descriptor_is("()J")
        {
            let invocation = invocation?;
            let value = self.view_unique_drawing_id(invocation)?;

            return Some(DexExecutionResult::Value(DexValue::Long(value)));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "getDrawingTime"
            && method.proto.descriptor_is("()J")
        {
            let invocation = invocation?;
            let value = self.read_view_drawing_time(invocation)?;

            return Some(DexExecutionResult::Value(DexValue::Long(value)));
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "findViewById"
            && method.proto.descriptor_is("(I)Landroid/view/View;")
        {
            let invocation = invocation?;
            let value = self.view_find_view_by_id(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/widget/Toolbar;"
            && method.name == "setNavigationIcon"
            && matches!(
                method.proto.descriptor().as_str(),
                "(I)V" | "(Landroid/graphics/drawable/Drawable;)V"
            )
        {
            let invocation = invocation?;
            self.write_toolbar_navigation_icon(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/Toolbar;"
            && method.name == "setNavigationOnClickListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/View$OnClickListener;)V")
        {
            let invocation = invocation?;
            self.write_view_click_listener(invocation)?;
            if let Some(listener) = invocation.arguments.get(1) {
                self.runtime.borrow_mut().framework.app.action_bar_nav_click =
                    Some(listener.clone());
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/AdapterView;"
            && method.name == "setOnItemLongClickListener"
            && method.proto.descriptor()
                == "(Landroid/widget/AdapterView$OnItemLongClickListener;)V"
        {
            let invocation = invocation?;
            self.write_view_listener_field(
                invocation,
                "Landroid/widget/AdapterView;",
                "Landroid/widget/AdapterView$OnItemLongClickListener;",
                "onItemLongClickListener",
            )?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "setOnHierarchyChangeListener"
            && method
                .proto
                .descriptor_is("(Landroid/view/ViewGroup$OnHierarchyChangeListener;)V")
        {
            let invocation = invocation?;
            self.write_view_hierarchy_change_listener(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "removeAllViews"
            && method.proto.descriptor_is("()V")
        {
            if let Some(invocation) = invocation {
                self.view_group_remove_all_views(invocation)?;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "removeView"
            && method.proto.descriptor_is("(Landroid/view/View;)V")
        {
            let invocation = invocation?;
            self.view_group_remove_view(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "removeViewAt"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.view_group_remove_view_at(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "addView"
            && method.proto.descriptor_is("(Landroid/view/View;)V")
        {
            if let Some(invocation) = invocation {
                self.view_group_add_view(invocation)?;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "addView"
            && method.proto.descriptor()
                == "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V"
        {
            let invocation = invocation?;
            self.view_group_add_view_with_layout_params(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewManager;"
            && method.name == "addView"
            && method.proto.descriptor()
                == "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V"
        {
            let invocation = invocation?;
            self.view_manager_add_view(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if matches!(
            method.class_descriptor.as_str(),
            "Landroid/view/ViewManager;" | "Landroid/view/WindowManager;"
        ) && matches!(method.name.as_str(), "removeView" | "removeViewImmediate")
            && method.proto.descriptor_is("(Landroid/view/View;)V")
        {
            let invocation = invocation?;
            self.view_manager_remove_view(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewManager;"
            && method.name == "updateViewLayout"
            && method.proto.descriptor()
                == "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V"
        {
            let invocation = invocation?;
            self.view_manager_update_view_layout(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "addView"
            && method.proto.descriptor_is("(Landroid/view/View;I)V")
        {
            let invocation = invocation?;
            self.view_group_add_view_at_index(invocation, false)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "addView"
            && method.proto.descriptor()
                == "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;)V"
        {
            let invocation = invocation?;
            self.view_group_add_view_at_index(invocation, true)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "addViewInLayout"
            && method.proto.descriptor()
                == "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;Z)Z"
        {
            let invocation = invocation?;
            let value = self.view_group_add_view_in_layout(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "getChildCount"
            && method.proto.descriptor_is("()I")
        {
            let value = invocation
                .and_then(|invocation| self.view_group_child_count(invocation))
                .unwrap_or(0);

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "getChildAt"
            && method.proto.descriptor_is("(I)Landroid/view/View;")
        {
            let invocation = invocation?;
            let value = self.view_group_child_at(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "setDescendantFocusability"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(invocation, &view_group_descendant_focusability_field())?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "getDescendantFocusability"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.read_view_int_field(
                invocation,
                &view_group_descendant_focusability_field(),
                0,
            )?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && matches!(method.name.as_str(), "setClipChildren" | "setClipToPadding")
            && method.proto.descriptor_is("(Z)V")
        {
            let invocation = invocation?;
            self.write_view_int_field(invocation, &view_group_clip_field(&method.name))?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && matches!(method.name.as_str(), "getClipChildren" | "getClipToPadding")
            && method.proto.descriptor_is("()Z")
        {
            let invocation = invocation?;
            let value =
                self.read_view_int_field(invocation, &view_group_clip_field(&method.name), 1)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "requestLayout"
            && method.proto.descriptor_is("()V")
        {
            if let Some(invocation) = invocation {
                self.write_view_layout_requested(invocation)?;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewGroup;"
            && method.name == "setLayoutTransition"
            && method
                .proto
                .descriptor_is("(Landroid/animation/LayoutTransition;)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewConfiguration;"
            && method.name == "get"
            && method.proto.descriptor()
                == "(Landroid/content/Context;)Landroid/view/ViewConfiguration;"
        {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/view/ViewConfiguration;.bootstrap"),
            )));
        }

        if method.class_descriptor == "Landroid/view/KeyCharacterMap;"
            && method.name == "load"
            && method
                .proto
                .descriptor_is("(I)Landroid/view/KeyCharacterMap;")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1 {
                return None;
            }
            let DexValue::Int(device_id) = invocation.arguments[0] else {
                return None;
            };

            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from(format!("Landroid/view/KeyCharacterMap;:device:{device_id}")),
            )));
        }

        if method.class_descriptor == "Landroid/view/KeyCharacterMap;"
            && method.name == "getKeyboardType"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1
                || !dex_value_is_object_like(&invocation.arguments[0])
            {
                return None;
            }

            return Some(DexExecutionResult::Int(3));
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "getInstance"
            && method.proto.descriptor_is("()Landroid/view/Choreographer;")
        {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/view/Choreographer;:main"),
            )));
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "postFrameCallback"
            && method
                .proto
                .descriptor_is("(Landroid/view/Choreographer$FrameCallback;)V")
        {
            let invocation = invocation?;
            self.post_choreographer_frame_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "removeFrameCallback"
            && method
                .proto
                .descriptor_is("(Landroid/view/Choreographer$FrameCallback;)V")
        {
            let invocation = invocation?;
            self.remove_choreographer_frame_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "postFrameCallbackDelayed"
            && method
                .proto
                .descriptor_is("(Landroid/view/Choreographer$FrameCallback;J)V")
        {
            let invocation = invocation?;
            self.post_delayed_choreographer_frame_callback(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "postCallback"
            && method
                .proto
                .descriptor_is("(ILjava/lang/Runnable;Ljava/lang/Object;)V")
        {
            let invocation = invocation?;
            self.post_choreographer_callback(invocation, false)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "postCallbackDelayed"
            && method
                .proto
                .descriptor_is("(ILjava/lang/Runnable;Ljava/lang/Object;J)V")
        {
            let invocation = invocation?;
            self.post_choreographer_callback(invocation, true)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/Choreographer;"
            && method.name == "removeCallbacks"
            && method
                .proto
                .descriptor_is("(ILjava/lang/Runnable;Ljava/lang/Object;)V")
        {
            let invocation = invocation?;
            self.remove_choreographer_callbacks(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/ViewConfiguration;"
            && matches!(
                method.name.as_str(),
                "getScaledTouchSlop"
                    | "getScaledMinimumFlingVelocity"
                    | "getScaledMaximumFlingVelocity"
                    | "getTapTimeout"
                    | "getLongPressTimeout"
            )
            && method.proto.descriptor_is("()I")
        {
            return Some(DexExecutionResult::Int(view_configuration_int(
                &method.name,
            )));
        }

        if method.class_descriptor == "Landroid/view/ViewConfiguration;"
            && method.name == "shouldShowMenuShortcutsWhenKeyboardPresent"
            && method.proto.descriptor_is("()Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.matches_builtin_signature(
            "Landroid/view/ViewConfiguration;",
            "getScrollFriction",
            "()F",
        ) {
            return Some(DexExecutionResult::Value(DexValue::Float(0.015)));
        }

        if method.class_descriptor == "Landroid/view/ViewConfiguration;"
            && matches!(
                method.name.as_str(),
                "getScaledHorizontalScrollFactor" | "getScaledVerticalScrollFactor"
            )
            && method.proto.descriptor_is("()F")
        {
            return Some(DexExecutionResult::Value(DexValue::Float(64.0)));
        }

        if method.class_descriptor == "Landroid/view/WindowInsets$Builder;"
            && method.name == "<init>"
            && matches!(
                method.proto.descriptor().as_str(),
                "()V" | "(Landroid/view/WindowInsets;)V"
            )
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/WindowInsets$Builder;"
            && method.name == "build"
            && method.proto.descriptor_is("()Landroid/view/WindowInsets;")
        {
            let invocation = invocation?;
            let value = window_insets_builder_build(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/WindowInsets$Builder;"
            && method.name == "setSystemWindowInsets"
            && method.proto.descriptor()
                == "(Landroid/graphics/Insets;)Landroid/view/WindowInsets$Builder;"
        {
            let invocation = invocation?;
            let value = self.window_insets_builder_set_insets(invocation, "systemWindowInsets")?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/WindowInsets;"
            && method.name == "isVisible"
            && method.proto.descriptor_is("(I)Z")
        {
            let invocation = invocation?;
            let value = window_insets_is_visible(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/WindowInsets$Type;"
            && method.proto.descriptor_is("()I")
        {
            let value = window_insets_type_mask(&method.name)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/GestureDetector$SimpleOnGestureListener;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/GestureDetector;"
            && method.name == "<init>"
            && matches!(
                method.proto.descriptor().as_str(),
                "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;)V"
                    | "(Landroid/content/Context;Landroid/view/GestureDetector$OnGestureListener;Landroid/os/Handler;)V"
            )
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/GestureDetector;"
            && method.name == "setIsLongpressEnabled"
            && method.proto.descriptor_is("(Z)V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/View;"
            && method.name == "onTouchEvent"
            && method.proto.descriptor_is("(Landroid/view/MotionEvent;)Z")
        {
            let invocation = invocation?;
            let value = self.view_on_touch_event(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/GestureDetector;"
            && method.name == "onTouchEvent"
            && method.proto.descriptor_is("(Landroid/view/MotionEvent;)Z")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && matches!(method.name.as_str(), "getAction" | "getActionMasked")
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = if method.name == "getAction" {
                self.motion_event_action(invocation)?
            } else {
                self.motion_event_action_masked(invocation)?
            };

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getMetaState"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.motion_event_meta_state(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && matches!(method.name.as_str(), "getDownTime" | "getEventTime")
            && method.proto.descriptor_is("()J")
        {
            let invocation = invocation?;
            let field = if method.name == "getDownTime" {
                motion_event_down_time_field()
            } else {
                motion_event_event_time_field()
            };
            let value = self.motion_event_time(invocation, &field)?;

            return Some(DexExecutionResult::Value(DexValue::Long(value)));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "obtainNoHistory"
            && method
                .proto
                .descriptor_is("(Landroid/view/MotionEvent;)Landroid/view/MotionEvent;")
        {
            let invocation = invocation?;
            let value = self.motion_event_obtain_no_history(invocation)?;

            return Some(DexExecutionResult::Value(value));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "recycle"
            && method.proto.descriptor_is("()V")
        {
            let invocation = invocation?;
            if invocation.arguments.len() != 1 {
                return None;
            }
            if !dex_value_is_object_like(&invocation.arguments[0]) {
                return None;
            }

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && matches!(method.name.as_str(), "getX" | "getRawX")
            && matches!(method.proto.descriptor().as_str(), "()F" | "(I)F")
        {
            let invocation = invocation?;
            let value = self.motion_event_axis_value(invocation, &motion_event_x_field())?;

            return Some(DexExecutionResult::Value(DexValue::Float(value)));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && matches!(method.name.as_str(), "getY" | "getRawY")
            && matches!(method.proto.descriptor().as_str(), "()F" | "(I)F")
        {
            let invocation = invocation?;
            let value = self.motion_event_axis_value(invocation, &motion_event_y_field())?;

            return Some(DexExecutionResult::Value(DexValue::Float(value)));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getPressure"
            && matches!(method.proto.descriptor().as_str(), "()F" | "(I)F")
        {
            let invocation = invocation?;
            let value = self.motion_event_pressure(invocation)?;

            return Some(DexExecutionResult::Value(DexValue::Float(value)));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && matches!(method.name.as_str(), "getPointerCount" | "getActionIndex")
            && method.proto.descriptor_is("()I")
        {
            let value = if method.name == "getPointerCount" {
                1
            } else {
                0
            };

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getHistorySize"
            && method.proto.descriptor_is("()I")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getButtonState"
            && method.proto.descriptor_is("()I")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getSource"
            && method.proto.descriptor_is("()I")
        {
            let invocation = invocation?;
            let value = self.motion_event_source(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/InputEvent;"
            && method.name == "isFromSource"
            && method.proto.descriptor_is("(I)Z")
        {
            let invocation = invocation?;
            let value = self.input_event_is_from_source(invocation)?;

            return Some(DexExecutionResult::Int(value));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getClassification"
            && method.proto.descriptor_is("()I")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getPointerId"
            && method.proto.descriptor_is("(I)I")
        {
            return Some(DexExecutionResult::Int(0));
        }

        if method.class_descriptor == "Landroid/view/MotionEvent;"
            && method.name == "getToolType"
            && method.proto.descriptor_is("(I)I")
        {
            return Some(DexExecutionResult::Int(1));
        }

        if method.class_descriptor == "Landroid/animation/LayoutTransition;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/animation/AnimatorListenerAdapter;"
            && method.name == "<init>"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/animation/LayoutTransition;"
            && method.name == "disableTransitionType"
            && method.proto.descriptor_is("(I)V")
        {
            let invocation = invocation?;
            layout_transition_type(invocation)?;

            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/OverScroller;"
            && method.name == "<init>"
            && matches!(
                method.proto.descriptor().as_str(),
                "(Landroid/content/Context;)V"
                    | "(Landroid/content/Context;Landroid/view/animation/Interpolator;)V"
            )
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/EdgeEffect;"
            && method.name == "<init>"
            && matches!(
                method.proto.descriptor().as_str(),
                "(Landroid/content/Context;)V"
                    | "(Landroid/content/Context;Landroid/util/AttributeSet;)V"
            )
        {
            return Some(DexExecutionResult::Void);
        }

        if method.class_descriptor == "Landroid/widget/OverScroller;"
            && method.name == "abortAnimation"
            && method.proto.descriptor_is("()V")
        {
            return Some(DexExecutionResult::Void);
        }

        None
    }
}

fn window_insets_type_mask(name: &str) -> Option<i32> {
    match name {
        "statusBars" => Some(1),
        "navigationBars" => Some(2),
        "captionBar" => Some(4),
        "ime" => Some(8),
        "systemGestures" => Some(16),
        "mandatorySystemGestures" => Some(32),
        "tappableElement" => Some(64),
        "displayCutout" => Some(128),
        "systemOverlays" => Some(512),
        "systemBars" => Some(1 | 2 | 4),
        "all" => Some(-1),
        _ => None,
    }
}

fn window_insets_is_visible(invocation: &DexInvocation) -> Option<i32> {
    if invocation.arguments.len() != 2 || !dex_value_is_object_like(&invocation.arguments[0]) {
        return None;
    }

    let DexValue::Int(type_mask) = invocation.arguments[1] else {
        return None;
    };

    const IME: i32 = 8;

    if type_mask == IME {
        return Some(0);
    }

    Some(1)
}

fn view_window_insets_controller(invocation: &DexInvocation) -> Option<DexValue> {
    if invocation.arguments.len() != 1 || !dex_value_is_object_like(&invocation.arguments[0]) {
        return None;
    }

    Some(DexValue::Reference(std::rc::Rc::from(format!(
        "Landroid/view/WindowInsetsController;:view:{}",
        map_identity_key(&invocation.arguments[0])
    ))))
}

fn view_request_rectangle_on_screen(invocation: &DexInvocation) -> Option<()> {
    if invocation.arguments.len() != 3
        || !dex_value_is_object_like(&invocation.arguments[0])
        || !dex_value_is_object_like(&invocation.arguments[1])
    {
        return None;
    }

    let DexValue::Int(_) = invocation.arguments[2] else {
        return None;
    };

    Some(())
}
