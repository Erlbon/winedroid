use super::super::*;

pub(in crate::dex_run) trait MethodIntrinsicArguments {
    fn invocation_kind(&self) -> DexInvokeKind;
    fn argument_count(&self) -> usize;
    fn argument_value(&self, index: usize) -> Result<Option<DexValue>>;
    fn argument_object_id(&self, _index: usize) -> Option<u64> {
        None
    }
}

impl MethodIntrinsicArguments for DexInvocation {
    fn invocation_kind(&self) -> DexInvokeKind {
        self.kind
    }

    fn argument_count(&self) -> usize {
        self.arguments.len()
    }

    fn argument_value(&self, index: usize) -> Result<Option<DexValue>> {
        Ok(self.arguments.get(index).cloned())
    }
}

impl MethodIntrinsicArguments for DexInvocationFrame<'_> {
    fn invocation_kind(&self) -> DexInvokeKind {
        self.kind()
    }

    fn argument_count(&self) -> usize {
        DexInvocationFrame::argument_count(self)
    }

    fn argument_value(&self, index: usize) -> Result<Option<DexValue>> {
        self.read_argument(index)
    }

    fn argument_object_id(&self, index: usize) -> Option<u64> {
        let reg = *self.argument_registers().get(index)?;
        self.frame().read_object_id(reg)
    }
}

// cite: art interpreter_switch_impl-inl.h#IF_EQZ
pub(in crate::dex_run) fn null_assert_argument_is_non_null<A: MethodIntrinsicArguments + ?Sized>(
    invocation: &A,
    index: usize,
) -> Result<bool> {
    Ok(matches!(
        invocation.argument_value(index)?,
        Some(DexValue::String(_) | DexValue::Object(_) | DexValue::Reference(_))
    ))
}

// cite: art method_verifier.cc#SetTypesFromSignature, VerifyInvocationArgsFromIterator
pub(in crate::dex_run) fn null_assert_shortcut_applies<A: MethodIntrinsicArguments + ?Sized>(
    invocation: &A,
    resolved: &ResolvedMethod,
    argument_index: usize,
) -> Result<bool> {
    if invocation.invocation_kind() != DexInvokeKind::Static
        || method_parameter_word_count(&resolved.method.proto.parameters)
            != Some(invocation.argument_count())
    {
        return Ok(false);
    }

    null_assert_argument_is_non_null(invocation, argument_index)
}

pub(in crate::dex_run) fn invocation_int_argument<A: MethodIntrinsicArguments + ?Sized>(
    invocation: &A,
    index: usize,
) -> Result<Option<i32>> {
    Ok(invocation
        .argument_value(index)?
        .as_ref()
        .and_then(read_int_argument))
}

pub(in crate::dex_run) fn invocation_long_argument<A: MethodIntrinsicArguments + ?Sized>(
    invocation: &A,
    index: usize,
) -> Result<Option<i64>> {
    Ok(invocation
        .argument_value(index)?
        .as_ref()
        .and_then(read_long_argument))
}

pub(in crate::dex_run) fn invocation_float_argument<A: MethodIntrinsicArguments + ?Sized>(
    invocation: &A,
    index: usize,
) -> Result<Option<f32>> {
    Ok(invocation
        .argument_value(index)?
        .as_ref()
        .and_then(read_float_argument))
}

pub(in crate::dex_run) struct IntrinsicProgressableFeature {
    pub(in crate::dex_run) progress: f32,
    pub(in crate::dex_run) feature: DexValue,
}

pub(in crate::dex_run) struct IntrinsicMeasuredCubic {
    pub(in crate::dex_run) cubic: DexValue,
    pub(in crate::dex_run) size: f32,
    pub(in crate::dex_run) start_progress: f32,
    pub(in crate::dex_run) end_progress: f32,
}

#[derive(Clone)]
pub(in crate::dex_run) struct IntrinsicCubicObject {
    pub(in crate::dex_run) object: DexValue,
    pub(in crate::dex_run) values: [f32; 8],
}

impl DexRunInvocationHandler<'_> {
    pub(in crate::dex_run) fn invoke_resolved_intrinsic(
        &self,
        resolved: &ResolvedMethod,
        invocation: &DexInvocation,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(intrinsic) = self.program.method_intrinsic(resolved)? else {
            return Ok(None);
        };

        self.apply_method_intrinsic(resolved, intrinsic, invocation)
    }

    pub(in crate::dex_run) fn invoke_resolved_intrinsic_from_frame(
        &self,
        resolved: &ResolvedMethod,
        intrinsic: MethodIntrinsic,
        invocation: &DexInvocationFrame<'_>,
    ) -> Result<Option<DexInvocationResult>> {
        self.apply_method_intrinsic(resolved, intrinsic, invocation)
    }

    pub(in crate::dex_run) fn apply_method_intrinsic<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        resolved: &ResolvedMethod,
        intrinsic: MethodIntrinsic,
        invocation: &A,
    ) -> Result<Option<DexInvocationResult>> {
        match intrinsic {
            MethodIntrinsic::InstanceFieldGetter {
                receiver_arg,
                field_index,
                value_type,
            } => {
                if let Some(obj_id) = invocation.argument_object_id(receiver_arg) {
                    if let Some((ic_layout, ic_slot)) = self
                        .program
                        .field_inline_cache(resolved.dex_file_index, field_index)
                    {
                        let fast = self
                            .program
                            .runtime
                            .borrow()
                            .heap
                            .instance_fields
                            .object_field_tag_word_if_layout(obj_id, ic_layout, ic_slot);
                        if let Some((tag, word)) = fast {
                            match (value_type, tag) {
                                (IntrinsicFieldValueType::Int, FIELD_TAG_INT) => {
                                    return Ok(Some(DexInvocationResult::RawValue(
                                        DexPendingResult::from_int(word as u32 as i32),
                                    )));
                                }
                                (IntrinsicFieldValueType::Float, FIELD_TAG_FLOAT) => {
                                    return Ok(Some(DexInvocationResult::RawValue(
                                        DexPendingResult::from_float(f32::from_bits(word as u32)),
                                    )));
                                }
                                (IntrinsicFieldValueType::Long, FIELD_TAG_LONG) => {
                                    return Ok(Some(DexInvocationResult::RawValue(
                                        DexPendingResult::from_long(word as i64),
                                    )));
                                }
                                (IntrinsicFieldValueType::Object, FIELD_TAG_OBJECT) => {
                                    return Ok(Some(DexInvocationResult::RawValue(
                                        DexPendingResult::from_object_id(word),
                                    )));
                                }
                                (IntrinsicFieldValueType::Object, FIELD_TAG_NULL) => {
                                    return Ok(Some(DexInvocationResult::RawValue(
                                        DexPendingResult::from_null(),
                                    )));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                let Some(receiver) = invocation.argument_value(receiver_arg)? else {
                    return Ok(None);
                };
                let Some(value) = self.read_intrinsic_instance_field(
                    resolved.dex_file_index,
                    field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                if !intrinsic_value_matches_type(value_type, &value) {
                    return Ok(None);
                }
                Ok(Some(DexInvocationResult::Value(value)))
            }
            MethodIntrinsic::FloatPack { high_arg, low_arg } => {
                let Some(high) = invocation_float_argument(invocation, high_arg)? else {
                    return Ok(None);
                };
                let Some(low) = invocation_float_argument(invocation, low_arg)? else {
                    return Ok(None);
                };
                Ok(Some(DexInvocationResult::RawValue(
                    DexPendingResult::from_long(pack_float_pair(high, low)),
                )))
            }
            MethodIntrinsic::AffineFloatPack {
                receiver_arg,
                x_arg,
                y_arg,
                x_offset_field_index,
                scale_field_index,
                y_offset_field_index,
            } => {
                let Some(receiver) = invocation.argument_value(receiver_arg)? else {
                    return Ok(None);
                };
                let Some(x) = invocation_float_argument(invocation, x_arg)? else {
                    return Ok(None);
                };
                let Some(y) = invocation_float_argument(invocation, y_arg)? else {
                    return Ok(None);
                };
                let Some(x_offset) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    x_offset_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(scale) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    scale_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(y_offset) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    y_offset_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                Ok(Some(DexInvocationResult::Value(DexValue::Long(
                    pack_float_pair((x + x_offset) / scale, (y + y_offset) / scale),
                ))))
            }
            // cite: androidx Matrix.kt#map
            MethodIntrinsic::MatrixPointTransform {
                receiver_arg,
                x_arg,
                y_arg,
                matrix_field_index,
            } => self.apply_matrix_point_transform(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                x_arg,
                y_arg,
                matrix_field_index,
            ),
            MethodIntrinsic::LongHighFloat { value_arg } => {
                let Some(value) = invocation_long_argument(invocation, value_arg)? else {
                    return Ok(None);
                };
                let bits = (value >> 32) as i32;
                Ok(Some(DexInvocationResult::Value(DexValue::Float(
                    f32::from_bits(bits as u32),
                ))))
            }
            MethodIntrinsic::LongLowFloat { value_arg } => {
                let Some(value) = invocation_long_argument(invocation, value_arg)? else {
                    return Ok(None);
                };
                let bits = (value & 0xffff_ffff) as i32;
                Ok(Some(DexInvocationResult::Value(DexValue::Float(
                    f32::from_bits(bits as u32),
                ))))
            }
            MethodIntrinsic::FloatArrayGetter {
                receiver_arg,
                field_index,
                element_index,
            } => {
                let Some(receiver) = invocation.argument_value(receiver_arg)? else {
                    return Ok(None);
                };
                let Some(array) = self.read_intrinsic_instance_field(
                    resolved.dex_file_index,
                    field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(value) = self.program.read_array_value(&array, element_index) else {
                    return Ok(None);
                };
                let Some(value) = read_float_argument(&value) else {
                    return Ok(None);
                };
                Ok(Some(DexInvocationResult::Value(DexValue::Float(value))))
            }
            MethodIntrinsic::FloatArrayPairTransform {
                receiver_arg,
                transformer_arg,
                index_arg,
                array_field_index,
                transform_method_index,
                transform_is_interface,
            } => {
                let Some(receiver) = invocation.argument_value(receiver_arg)? else {
                    return Ok(None);
                };
                let Some(transformer) = invocation.argument_value(transformer_arg)? else {
                    return Ok(None);
                };
                let Some(index) = invocation_int_argument(invocation, index_arg)? else {
                    return Ok(None);
                };
                let Some(array) = self.read_intrinsic_instance_field(
                    resolved.dex_file_index,
                    array_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(x) = self
                    .program
                    .read_array_value(&array, index)
                    .and_then(|value| read_float_argument(&value))
                else {
                    return Ok(None);
                };
                let Some(next_index) = index.checked_add(1) else {
                    return Ok(None);
                };
                let Some(y) = self
                    .program
                    .read_array_value(&array, next_index)
                    .and_then(|value| read_float_argument(&value))
                else {
                    return Ok(None);
                };
                let kind = if transform_is_interface {
                    DexInvokeKind::Interface
                } else {
                    DexInvokeKind::Virtual
                };
                let Some(DexInvocationResult::Value(DexValue::Long(packed))) = self
                    .invoke_receiver_intrinsic_only(
                        resolved.dex_file_index,
                        transform_method_index,
                        kind,
                        vec![transformer, DexValue::Float(x), DexValue::Float(y)],
                    )?
                else {
                    return Ok(None);
                };
                let high = f32::from_bits(((packed >> 32) as i32) as u32);
                let low = f32::from_bits((packed as i32) as u32);
                if self
                    .program
                    .write_array_value(&array, index, DexValue::Float(high))
                    .is_none()
                {
                    return Ok(None);
                }
                if self
                    .program
                    .write_array_value(&array, next_index, DexValue::Float(low))
                    .is_none()
                {
                    return Ok(None);
                }
                Ok(Some(DexInvocationResult::Void))
            }
            MethodIntrinsic::FloatRemAddRem {
                left_arg,
                right_arg,
            } => {
                let Some(left) = invocation_float_argument(invocation, left_arg)? else {
                    return Ok(None);
                };
                let Some(right) = invocation_float_argument(invocation, right_arg)? else {
                    return Ok(None);
                };
                Ok(Some(DexInvocationResult::Value(DexValue::Float(
                    ((left % right) + right) % right,
                ))))
            }
            MethodIntrinsic::FloatLerp {
                start_arg,
                end_arg,
                fraction_arg,
            } => {
                let Some(start) = invocation_float_argument(invocation, start_arg)? else {
                    return Ok(None);
                };
                let Some(end) = invocation_float_argument(invocation, end_arg)? else {
                    return Ok(None);
                };
                let Some(fraction) = invocation_float_argument(invocation, fraction_arg)? else {
                    return Ok(None);
                };
                Ok(Some(DexInvocationResult::Value(DexValue::Float(
                    (fraction * end) + ((1.0 - fraction) * start),
                ))))
            }
            MethodIntrinsic::FloatAtan2Normalize {
                x_arg,
                y_arg,
                limit_field_index,
            } => {
                let Some(x) = invocation_float_argument(invocation, x_arg)? else {
                    return Ok(None);
                };
                let Some(y) = invocation_float_argument(invocation, y_arg)? else {
                    return Ok(None);
                };
                let Some(limit) =
                    self.read_intrinsic_static_float(resolved.dex_file_index, limit_field_index)?
                else {
                    return Ok(None);
                };
                let angle = (f64::from(y)).atan2(f64::from(x)) as f32;
                Ok(Some(DexInvocationResult::Value(DexValue::Float(
                    (angle + limit) % limit,
                ))))
            }
            MethodIntrinsic::CubicFloatArrayPack {
                receiver_arg,
                t_arg,
                field_index,
            } => {
                let Some(receiver) = invocation.argument_value(receiver_arg)? else {
                    return Ok(None);
                };
                let Some(t) = invocation_float_argument(invocation, t_arg)? else {
                    return Ok(None);
                };
                let Some((x, y)) = self.compute_cubic_float_array_point(
                    resolved.dex_file_index,
                    field_index,
                    &receiver,
                    t,
                )?
                else {
                    return Ok(None);
                };
                Ok(Some(DexInvocationResult::Value(DexValue::Long(
                    pack_float_pair(x, y),
                ))))
            }
            MethodIntrinsic::PathAngleDelta {
                receiver_arg,
                t_arg,
                curve_field_index,
                curve_array_field_index,
                anchor_field_index,
                anchor_x_field_index,
                anchor_y_field_index,
                start_angle_field_index,
                offset_field_index,
                limit_field_index,
            } => {
                let Some(receiver) = invocation.argument_value(receiver_arg)? else {
                    return Ok(None);
                };
                let Some(t) = invocation_float_argument(invocation, t_arg)? else {
                    return Ok(None);
                };
                let Some(curve) = self.read_intrinsic_instance_field(
                    resolved.dex_file_index,
                    curve_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(anchor) = self.read_intrinsic_instance_field(
                    resolved.dex_file_index,
                    anchor_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some((x, y)) = self.compute_cubic_float_array_point(
                    resolved.dex_file_index,
                    curve_array_field_index,
                    &curve,
                    t,
                )?
                else {
                    return Ok(None);
                };
                let Some(anchor_x) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    anchor_x_field_index,
                    &anchor,
                )?
                else {
                    return Ok(None);
                };
                let Some(anchor_y) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    anchor_y_field_index,
                    &anchor,
                )?
                else {
                    return Ok(None);
                };
                let Some(start_angle) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    start_angle_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(offset) = self.read_intrinsic_instance_float(
                    resolved.dex_file_index,
                    offset_field_index,
                    &receiver,
                )?
                else {
                    return Ok(None);
                };
                let Some(limit) =
                    self.read_intrinsic_static_float(resolved.dex_file_index, limit_field_index)?
                else {
                    return Ok(None);
                };
                let angle = (f64::from(y - anchor_y)).atan2(f64::from(x - anchor_x)) as f32;
                let normalized = (angle + limit) % limit;
                let delta = ((normalized - start_angle) % limit + limit) % limit;
                Ok(Some(DexInvocationResult::Value(DexValue::Float(
                    (delta - offset).abs(),
                ))))
            }
            // cite: androidx Cubic.kt#transformed, transform, transformOnePoint
            MethodIntrinsic::CubicTransform {
                receiver_arg,
                transformer_arg,
                points_field_index,
                mutable_cubic_type_index,
                transform_method_index,
            } => self.apply_cubic_transform(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                transformer_arg,
                points_field_index,
                mutable_cubic_type_index,
                transform_method_index,
            ),
            // cite: androidx Features.kt#Edge, transformed
            MethodIntrinsic::FeatureEdgeTransform {
                receiver_arg,
                transformer_arg,
                cubics_field_index,
                edge_type_index,
                cubic_transform_method_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            } => self.apply_feature_edge_transform(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                transformer_arg,
                cubics_field_index,
                edge_type_index,
                cubic_transform_method_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            ),
            // cite: androidx Features.kt#Corner, transformed
            MethodIntrinsic::FeatureCornerTransform {
                receiver_arg,
                transformer_arg,
                cubics_field_index,
                vertex_field_index,
                rounded_center_field_index,
                convex_field_index,
                corner_type_index,
                cubic_transform_method_index,
                point_transform_method_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            } => self.apply_feature_corner_transform(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                transformer_arg,
                cubics_field_index,
                vertex_field_index,
                rounded_center_field_index,
                convex_field_index,
                corner_type_index,
                cubic_transform_method_index,
                point_transform_method_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            ),
            // cite: androidx FeatureMapping.kt#featureDistSquared, featureRepresentativePoint
            // cite: androidx Point.kt#getDistanceSquared
            MethodIntrinsic::FeatureDistanceSquared {
                left_arg,
                right_arg,
                corner_type_index,
                convex_field_index,
                cubics_field_index,
                cubic_points_field_index,
            } => self.apply_feature_distance_squared(
                resolved.dex_file_index,
                invocation,
                left_arg,
                right_arg,
                corner_type_index,
                convex_field_index,
                cubics_field_index,
                cubic_points_field_index,
            ),
            // cite: androidx PolygonMeasure.kt#measurePolygon, MeasuredCubic
            MethodIntrinsic::MeasuredPolygonMeasure {
                measurer_arg,
                polygon_arg,
                polygon_features_field_index,
                feature_cubics_field_index,
                cubic_points_field_index,
                corner_type_index,
                center_x_field_index,
                center_y_field_index,
                measured_polygon_measurer_field_index,
                measured_polygon_cubics_field_index,
                measured_polygon_features_field_index,
                measured_cubic_owner_field_index,
                measured_cubic_cubic_field_index,
                measured_cubic_size_field_index,
                measured_cubic_start_field_index,
                measured_cubic_end_field_index,
                progress_feature_progress_field_index,
                progress_feature_feature_field_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            } => self.apply_measured_polygon_measure(
                resolved.dex_file_index,
                invocation,
                measurer_arg,
                polygon_arg,
                polygon_features_field_index,
                feature_cubics_field_index,
                cubic_points_field_index,
                corner_type_index,
                center_x_field_index,
                center_y_field_index,
                measured_polygon_measurer_field_index,
                measured_polygon_cubics_field_index,
                measured_polygon_features_field_index,
                measured_cubic_owner_field_index,
                measured_cubic_cubic_field_index,
                measured_cubic_size_field_index,
                measured_cubic_start_field_index,
                measured_cubic_end_field_index,
                progress_feature_progress_field_index,
                progress_feature_feature_field_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            ),
            // cite: androidx RoundedPolygon.kt#RoundedPolygon, cubics
            // cite: androidx Cubic.kt#zeroLength, split
            MethodIntrinsic::RoundedPolygonConstructor {
                receiver_arg,
                features_arg,
                center_x_arg,
                center_y_arg,
                features_field_index,
                center_x_field_index,
                center_y_field_index,
                cubics_field_index,
                feature_cubics_field_index,
                cubic_points_field_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            } => self.apply_rounded_polygon_constructor(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                features_arg,
                center_x_arg,
                center_y_arg,
                features_field_index,
                center_x_field_index,
                center_y_field_index,
                cubics_field_index,
                feature_cubics_field_index,
                cubic_points_field_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            ),
            // cite: androidx RoundedPolygon.kt#transformed
            MethodIntrinsic::RoundedPolygonTransform {
                receiver_arg,
                transformer_arg,
                features_field_index,
                center_x_field_index,
                center_y_field_index,
                feature_transform_method_index,
                point_transform_method_index,
                constructor_method_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            } => self.apply_rounded_polygon_transform(
                resolved,
                invocation,
                receiver_arg,
                transformer_arg,
                features_field_index,
                center_x_field_index,
                center_y_field_index,
                feature_transform_method_index,
                point_transform_method_index,
                constructor_method_index,
                list_freeze_method_index,
                list_array_field_index,
                list_size_field_index,
                list_read_only_field_index,
                list_mod_count_field_index,
            ),
            // cite: androidx RoundedPolygon.kt#calculateBounds
            // cite: androidx Cubic.kt#calculateBounds, zeroLength
            MethodIntrinsic::RoundedPolygonBounds {
                polygon_arg,
                bounds_arg,
                mask_arg,
                cubics_field_index,
                cubic_points_field_index,
            } => self.apply_rounded_polygon_bounds(
                resolved.dex_file_index,
                invocation,
                polygon_arg,
                bounds_arg,
                mask_arg,
                cubics_field_index,
                cubic_points_field_index,
            ),
            // cite: androidx RoundedPolygon.kt#normalized
            MethodIntrinsic::RoundedPolygonNormalized {
                receiver_arg,
                bounds_method_index,
                transformer_type_index,
                transformer_constructor_method_index,
                transform_method_index,
            } => self.apply_rounded_polygon_normalized(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                bounds_method_index,
                transformer_type_index,
                transformer_constructor_method_index,
                transform_method_index,
            ),
            MethodIntrinsic::MeasuredCubicCut {
                receiver_arg,
                progress_arg,
                cubic_field_index,
                size_field_index,
                start_field_index,
                end_field_index,
                owner_field_index,
                owner_center_field_index,
                center_x_field_index,
                center_y_field_index,
                cubic_points_field_index,
                pair_first_field_index,
                pair_second_field_index,
            } => self.apply_measured_cubic_cut(
                resolved,
                invocation,
                receiver_arg,
                progress_arg,
                cubic_field_index,
                size_field_index,
                start_field_index,
                end_field_index,
                owner_field_index,
                owner_center_field_index,
                center_x_field_index,
                center_y_field_index,
                cubic_points_field_index,
                pair_first_field_index,
                pair_second_field_index,
            ),
            MethodIntrinsic::CircularFloatInterpolation {
                x_arg,
                y_arg,
                progress_arg,
                array_field_index,
                size_field_index,
            } => {
                let Some(x_values) = invocation.argument_value(x_arg)? else {
                    return Ok(None);
                };
                let Some(y_values) = invocation.argument_value(y_arg)? else {
                    return Ok(None);
                };
                let Some(progress) = invocation_float_argument(invocation, progress_arg)? else {
                    return Ok(None);
                };
                if !(0.0..=1.0).contains(&progress) {
                    return Ok(None);
                }
                let Some(size) = self
                    .read_intrinsic_instance_field(
                        resolved.dex_file_index,
                        size_field_index,
                        &x_values,
                    )?
                    .and_then(|value| read_int_argument(&value))
                else {
                    return Ok(None);
                };
                if size <= 0 {
                    return Ok(None);
                }

                for index in 0..size {
                    let Some(x_start) = self.read_intrinsic_float_vector_value(
                        resolved.dex_file_index,
                        array_field_index,
                        &x_values,
                        index,
                    )?
                    else {
                        return Ok(None);
                    };
                    let Some(next_index) = index.checked_add(1).map(|value| value % size) else {
                        return Ok(None);
                    };
                    let Some(x_end) = self.read_intrinsic_float_vector_value(
                        resolved.dex_file_index,
                        array_field_index,
                        &x_values,
                        next_index,
                    )?
                    else {
                        return Ok(None);
                    };
                    let contains = if x_end >= x_start {
                        x_start <= progress && progress <= x_end
                    } else {
                        progress >= x_start || progress <= x_end
                    };
                    if !contains {
                        continue;
                    }

                    let x_delta = ((x_end - x_start) % 1.0 + 1.0) % 1.0;
                    let Some(y_start) = self.read_intrinsic_float_vector_value(
                        resolved.dex_file_index,
                        array_field_index,
                        &y_values,
                        index,
                    )?
                    else {
                        return Ok(None);
                    };
                    let Some(y_end) = self.read_intrinsic_float_vector_value(
                        resolved.dex_file_index,
                        array_field_index,
                        &y_values,
                        next_index,
                    )?
                    else {
                        return Ok(None);
                    };
                    let y_delta = ((y_end - y_start) % 1.0 + 1.0) % 1.0;
                    let fraction = if x_delta < 0.001 {
                        0.5
                    } else {
                        ((progress - x_start) % 1.0 + 1.0) % 1.0 / x_delta
                    };
                    let interpolated = ((y_delta * fraction + y_start) % 1.0 + 1.0) % 1.0;
                    return Ok(Some(DexInvocationResult::Value(DexValue::Float(
                        interpolated,
                    ))));
                }

                Ok(None)
            }
            // cite: libcore Object.java#equals
            MethodIntrinsic::ObjectEquals {
                left_arg,
                right_arg,
            } => {
                let Some(left) = invocation.argument_value(left_arg)? else {
                    return Ok(None);
                };
                let Some(right) = invocation.argument_value(right_arg)? else {
                    return Ok(None);
                };
                let equals_invocation = DexInvocation {
                    kind: DexInvokeKind::Virtual,
                    range: false,
                    method_index: 0,
                    argument_registers: Default::default(),
                    arguments: smallvec::smallvec![left, right],
                };
                let value = self
                    .program
                    .runtime_object_equals(&equals_invocation, self.depth + 1)?;

                Ok(Some(DexInvocationResult::Value(DexValue::Int(value))))
            }
            // cite: libcore Arrays.java#copyOf
            // cite: libcore System.java#arraycopy
            MethodIntrinsic::ObjectArrayGapInsert {
                receiver_arg,
                index_arg,
                count_arg,
                array_field_index,
                size_field_index,
            } => self.apply_object_array_gap_insert(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                index_arg,
                count_arg,
                array_field_index,
                size_field_index,
            ),
            // cite: libcore AbstractList.java#modCount
            // cite: libcore Arrays.java#copyOf
            MethodIntrinsic::ObjectArrayAppend {
                receiver_arg,
                value_arg,
                array_field_index,
                size_field_index,
                read_only_field_index,
                mod_count_field_index,
            } => self.apply_object_array_append(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                value_arg,
                array_field_index,
                size_field_index,
                read_only_field_index,
                mod_count_field_index,
            ),
            // cite: androidx SlotTable.kt#insertSlots, moveSlotGapTo
            // cite: libcore System.java#arraycopy
            MethodIntrinsic::SlotObjectGapEnsure {
                receiver_arg,
                count_arg,
                anchor_arg,
                slot_index_field_index,
                slot_limit_field_index,
                object_array_field_index,
                object_gap_start_field_index,
                object_gap_size_field_index,
                object_anchor_field_index,
                group_array_field_index,
                group_gap_start_field_index,
                group_gap_size_field_index,
            } => self.apply_slot_object_gap_ensure(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                count_arg,
                anchor_arg,
                slot_index_field_index,
                slot_limit_field_index,
                object_array_field_index,
                object_gap_start_field_index,
                object_gap_size_field_index,
                object_anchor_field_index,
                group_array_field_index,
                group_gap_start_field_index,
                group_gap_size_field_index,
            ),
            // cite: androidx SlotTable.kt#update, rawUpdate, skip, set, insertSlots, moveSlotGapTo
            MethodIntrinsic::SlotObjectUpdate {
                receiver_arg,
                value_arg,
                insert_count_field_index,
                insert_anchor_field_index,
                slot_index_field_index,
                slot_limit_field_index,
                object_array_field_index,
                object_gap_start_field_index,
                object_gap_size_field_index,
                object_anchor_field_index,
                group_array_field_index,
                group_gap_start_field_index,
                group_gap_size_field_index,
            } => self.apply_slot_object_update(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                value_arg,
                insert_count_field_index,
                insert_anchor_field_index,
                slot_index_field_index,
                slot_limit_field_index,
                object_array_field_index,
                object_gap_start_field_index,
                object_gap_size_field_index,
                object_anchor_field_index,
                group_array_field_index,
                group_gap_start_field_index,
                group_gap_size_field_index,
            ),
            // cite: androidx SlotTable.kt#dataIndex, dataAnchorToDataIndex
            MethodIntrinsic::SlotGroupDataIndex {
                receiver_arg,
                groups_arg,
                address_arg,
                group_array_field_index,
                object_array_field_index,
                object_gap_size_field_index,
            } => self.apply_slot_group_data_index(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                groups_arg,
                address_arg,
                group_array_field_index,
                object_array_field_index,
                object_gap_size_field_index,
            ),
            // cite: androidx SlotTable.kt#size, capacity
            MethodIntrinsic::SlotGroupSize {
                receiver_arg,
                group_array_field_index,
                group_gap_size_field_index,
            } => self.apply_slot_group_size(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                group_array_field_index,
                group_gap_size_field_index,
            ),
            // cite: androidx SlotTable.kt#groupIndexToAddress
            MethodIntrinsic::SlotGroupAddress {
                receiver_arg,
                index_arg,
                group_gap_start_field_index,
                group_gap_size_field_index,
            } => self.apply_slot_group_address(
                resolved.dex_file_index,
                invocation,
                receiver_arg,
                index_arg,
                group_gap_start_field_index,
                group_gap_size_field_index,
            ),
        }
    }

    fn apply_measured_cubic_cut<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        resolved: &ResolvedMethod,
        invocation: &A,
        receiver_arg: usize,
        progress_arg: usize,
        cubic_field_index: u32,
        size_field_index: u32,
        start_field_index: u32,
        end_field_index: u32,
        owner_field_index: u32,
        owner_center_field_index: u32,
        center_x_field_index: u32,
        center_y_field_index: u32,
        cubic_points_field_index: u32,
        pair_first_field_index: u32,
        pair_second_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(progress) = invocation_float_argument(invocation, progress_arg)? else {
            return Ok(None);
        };
        let Some(cubic) = self.read_intrinsic_instance_field(
            resolved.dex_file_index,
            cubic_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(owner) = self.read_intrinsic_instance_field(
            resolved.dex_file_index,
            owner_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(center) = self.read_intrinsic_instance_field(
            resolved.dex_file_index,
            owner_center_field_index,
            &owner,
        )?
        else {
            return Ok(None);
        };
        let Some(size) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            size_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(start) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            start_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(end) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            end_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        if end < start {
            return Ok(None);
        }
        let Some(center_x) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            center_x_field_index,
            &center,
        )?
        else {
            return Ok(None);
        };
        let Some(center_y) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            center_y_field_index,
            &center,
        )?
        else {
            return Ok(None);
        };
        let Some(values) = self.read_intrinsic_cubic_values(
            resolved.dex_file_index,
            cubic_points_field_index,
            &cubic,
        )?
        else {
            return Ok(None);
        };

        let clamped = coerce_float_in(progress, start, end);
        let fraction = (clamped - start) / (end - start);
        let target = fraction * size;
        let start_angle = graphics_vector_angle(values[0] - center_x, values[1] - center_y);
        let cut = measured_cubic_cut_t(&values, center_x, center_y, start_angle, target);
        if 0.0 > cut || cut > 1.0 {
            return Ok(None);
        }

        let (left_values, right_values) = split_cubic_values(&values, cut);
        let Some(left_cubic) = self.allocate_intrinsic_cubic(
            resolved.dex_file_index,
            cubic_points_field_index,
            left_values,
        )?
        else {
            return Ok(None);
        };
        let Some(right_cubic) = self.allocate_intrinsic_cubic(
            resolved.dex_file_index,
            cubic_points_field_index,
            right_values,
        )?
        else {
            return Ok(None);
        };
        let Some(left) = self.allocate_intrinsic_measured_cubic(
            resolved,
            cubic_field_index,
            size_field_index,
            start_field_index,
            end_field_index,
            owner_field_index,
            cubic_points_field_index,
            &owner,
            left_cubic,
            left_values,
            center_x,
            center_y,
            start,
            clamped,
        )?
        else {
            return Ok(None);
        };
        let Some(right) = self.allocate_intrinsic_measured_cubic(
            resolved,
            cubic_field_index,
            size_field_index,
            start_field_index,
            end_field_index,
            owner_field_index,
            cubic_points_field_index,
            &owner,
            right_cubic,
            right_values,
            center_x,
            center_y,
            clamped,
            end,
        )?
        else {
            return Ok(None);
        };
        let first_field = self
            .program
            .field_id(resolved.dex_file_index, pair_first_field_index)?;
        let second_field = self
            .program
            .field_id(resolved.dex_file_index, pair_second_field_index)?;
        if first_field.class_descriptor != second_field.class_descriptor {
            return Ok(None);
        }
        let pair = self
            .program
            .allocate_object(first_field.class_descriptor.clone());
        if !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            pair_first_field_index,
            &pair,
            left,
        )? || !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            pair_second_field_index,
            &pair,
            right,
        )? {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Value(pair)))
    }

    fn allocate_intrinsic_cubic(
        &self,
        dex_file_index: usize,
        cubic_points_field_index: u32,
        values: [f32; 8],
    ) -> Result<Option<DexValue>> {
        let points_field = self
            .program
            .field_id(dex_file_index, cubic_points_field_index)?;
        if points_field.type_descriptor != "[F" {
            return Ok(None);
        }
        let points = self.program.allocate_filled_array(
            "[F".to_owned(),
            values.into_iter().map(DexValue::Float).collect(),
        );
        let cubic = self
            .program
            .allocate_object(points_field.class_descriptor.clone());
        if !self.write_intrinsic_instance_value(
            dex_file_index,
            cubic_points_field_index,
            &cubic,
            points,
        )? {
            return Ok(None);
        }

        Ok(Some(cubic))
    }

    fn allocate_intrinsic_measured_cubic(
        &self,
        resolved: &ResolvedMethod,
        cubic_field_index: u32,
        size_field_index: u32,
        start_field_index: u32,
        end_field_index: u32,
        owner_field_index: u32,
        cubic_points_field_index: u32,
        owner: &DexValue,
        cubic: DexValue,
        values: [f32; 8],
        center_x: f32,
        center_y: f32,
        start: f32,
        end: f32,
    ) -> Result<Option<DexValue>> {
        if end < start {
            return Ok(None);
        }
        let receiver = self
            .program
            .allocate_object(resolved.class_descriptor.clone());
        let size = measured_cubic_size(&values, center_x, center_y);
        if !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            owner_field_index,
            &receiver,
            owner.clone(),
        )? || !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            cubic_field_index,
            &receiver,
            cubic,
        )? || !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            size_field_index,
            &receiver,
            DexValue::Float(size),
        )? || !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            start_field_index,
            &receiver,
            DexValue::Float(start),
        )? || !self.write_intrinsic_instance_value(
            resolved.dex_file_index,
            end_field_index,
            &receiver,
            DexValue::Float(end),
        )? {
            return Ok(None);
        }
        let Some(stored_cubic) = self.read_intrinsic_instance_field(
            resolved.dex_file_index,
            cubic_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        if self
            .read_intrinsic_cubic_values(
                resolved.dex_file_index,
                cubic_points_field_index,
                &stored_cubic,
            )?
            .is_none()
        {
            return Ok(None);
        }

        Ok(Some(receiver))
    }

    fn apply_matrix_point_transform<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        x_arg: usize,
        y_arg: usize,
        matrix_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(x) = invocation_float_argument(invocation, x_arg)? else {
            return Ok(None);
        };
        let Some(y) = invocation_float_argument(invocation, y_arg)? else {
            return Ok(None);
        };
        let matrix_field = self.program.field_id(dex_file_index, matrix_field_index)?;
        if matrix_field.type_descriptor != "[F" {
            return Ok(None);
        }
        let Some(matrix) =
            self.read_intrinsic_instance_field(dex_file_index, matrix_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let runtime = self.program.runtime.borrow();
        let Some(values) = runtime.heap.array_entries.get_by_value(&matrix) else {
            return Ok(None);
        };
        if values.len() < 16 {
            return Ok(Some(DexInvocationResult::Value(DexValue::Long(
                pack_float_pair(x, y),
            ))));
        }
        let mut matrix = [0.0f32; 16];
        for (index, target) in matrix.iter_mut().enumerate() {
            let Some(value) = values
                .get_value(index)
                .and_then(|entry| read_float_argument(&entry))
            else {
                return Ok(None);
            };
            *target = value;
        }
        let z = (matrix[3] * x) + (matrix[7] * y) + matrix[15];
        let inverse_z = 1.0f32 / z;
        let p_z = if inverse_z.is_finite() {
            inverse_z
        } else {
            0.0
        };
        let transformed_x = p_z * ((matrix[0] * x) + (matrix[4] * y) + matrix[12]);
        let transformed_y = p_z * ((matrix[1] * x) + (matrix[5] * y) + matrix[13]);

        Ok(Some(DexInvocationResult::Value(DexValue::Long(
            pack_float_pair(transformed_x, transformed_y),
        ))))
    }

    fn apply_cubic_transform<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        transformer_arg: usize,
        points_field_index: u32,
        mutable_cubic_type_index: u32,
        transform_method_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(transformer) = invocation.argument_value(transformer_arg)? else {
            return Ok(None);
        };
        let Some(mut values) =
            self.read_intrinsic_cubic_values(dex_file_index, points_field_index, &receiver)?
        else {
            return Ok(None);
        };
        for index in [0usize, 2, 4, 6] {
            let Some(DexInvocationResult::Value(DexValue::Long(packed))) = self
                .invoke_receiver_intrinsic_only(
                    dex_file_index,
                    transform_method_index,
                    DexInvokeKind::Interface,
                    vec![
                        transformer.clone(),
                        DexValue::Float(values[index]),
                        DexValue::Float(values[index + 1]),
                    ],
                )?
            else {
                return Ok(None);
            };
            values[index] = f32::from_bits(((packed >> 32) as i32) as u32);
            values[index + 1] = f32::from_bits((packed as i32) as u32);
        }

        let points_field = self.program.field_id(dex_file_index, points_field_index)?;
        if points_field.type_descriptor != "[F" {
            return Ok(None);
        }
        let mutable_cubic_descriptor = self
            .program
            .type_descriptor(dex_file_index, mutable_cubic_type_index)?;
        if !mutable_cubic_descriptor.starts_with('L') {
            return Ok(None);
        }
        let points = self.program.allocate_filled_array(
            "[F".to_owned(),
            values.into_iter().map(DexValue::Float).collect(),
        );
        let cubic = self.program.allocate_object(mutable_cubic_descriptor);
        if !self.write_intrinsic_instance_value(
            dex_file_index,
            points_field_index,
            &cubic,
            points,
        )? {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Value(cubic)))
    }

    fn apply_feature_edge_transform<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        transformer_arg: usize,
        cubics_field_index: u32,
        edge_type_index: u32,
        cubic_transform_method_index: u32,
        list_freeze_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        list_read_only_field_index: u32,
        list_mod_count_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(transformer) = invocation.argument_value(transformer_arg)? else {
            return Ok(None);
        };
        let Some(cubics_list) =
            self.read_intrinsic_instance_field(dex_file_index, cubics_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(transformed) = self.transform_intrinsic_cubic_list(
            dex_file_index,
            &cubics_list,
            &transformer,
            cubic_transform_method_index,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };

        let Some(transformed_list) = self.allocate_intrinsic_list_builder(
            dex_file_index,
            list_freeze_method_index,
            list_array_field_index,
            list_size_field_index,
            list_read_only_field_index,
            list_mod_count_field_index,
            transformed,
        )?
        else {
            return Ok(None);
        };

        let edge_descriptor = self
            .program
            .type_descriptor(dex_file_index, edge_type_index)?;
        if !edge_descriptor.starts_with('L') {
            return Ok(None);
        }
        let edge = self.program.allocate_object(edge_descriptor);
        if !self.write_intrinsic_instance_value(
            dex_file_index,
            cubics_field_index,
            &edge,
            transformed_list,
        )? {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Value(edge)))
    }

    fn apply_feature_corner_transform<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        transformer_arg: usize,
        cubics_field_index: u32,
        vertex_field_index: u32,
        rounded_center_field_index: u32,
        convex_field_index: u32,
        corner_type_index: u32,
        cubic_transform_method_index: u32,
        point_transform_method_index: u32,
        list_freeze_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        list_read_only_field_index: u32,
        list_mod_count_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(transformer) = invocation.argument_value(transformer_arg)? else {
            return Ok(None);
        };
        let Some(cubics_list) =
            self.read_intrinsic_instance_field(dex_file_index, cubics_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(transformed) = self.transform_intrinsic_cubic_list(
            dex_file_index,
            &cubics_list,
            &transformer,
            cubic_transform_method_index,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };
        let Some(vertex) =
            self.read_intrinsic_instance_field(dex_file_index, vertex_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(rounded_center) = self.read_intrinsic_instance_field(
            dex_file_index,
            rounded_center_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(convex) =
            self.read_intrinsic_instance_bool(dex_file_index, convex_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(vertex) = read_long_argument(&vertex) else {
            return Ok(None);
        };
        let Some(rounded_center) = read_long_argument(&rounded_center) else {
            return Ok(None);
        };
        let Some(transformed_vertex) = self.transform_intrinsic_packed_point(
            dex_file_index,
            &transformer,
            vertex,
            point_transform_method_index,
        )?
        else {
            return Ok(None);
        };
        let Some(transformed_center) = self.transform_intrinsic_packed_point(
            dex_file_index,
            &transformer,
            rounded_center,
            point_transform_method_index,
        )?
        else {
            return Ok(None);
        };

        let Some(transformed_list) = self.allocate_intrinsic_list_builder(
            dex_file_index,
            list_freeze_method_index,
            list_array_field_index,
            list_size_field_index,
            list_read_only_field_index,
            list_mod_count_field_index,
            transformed,
        )?
        else {
            return Ok(None);
        };

        let corner_descriptor = self
            .program
            .type_descriptor(dex_file_index, corner_type_index)?;
        if !corner_descriptor.starts_with('L') {
            return Ok(None);
        }
        let corner = self.program.allocate_object(corner_descriptor);
        if !self.write_intrinsic_instance_value(
            dex_file_index,
            cubics_field_index,
            &corner,
            transformed_list,
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            vertex_field_index,
            &corner,
            DexValue::Long(transformed_vertex),
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            rounded_center_field_index,
            &corner,
            DexValue::Long(transformed_center),
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            convex_field_index,
            &corner,
            DexValue::Int(i32::from(convex)),
        )? {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Value(corner)))
    }

    fn apply_feature_distance_squared<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        left_arg: usize,
        right_arg: usize,
        corner_type_index: u32,
        convex_field_index: u32,
        cubics_field_index: u32,
        cubic_points_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(left) = invocation.argument_value(left_arg)? else {
            return Ok(None);
        };
        let Some(right) = invocation.argument_value(right_arg)? else {
            return Ok(None);
        };
        let corner_descriptor = self
            .program
            .type_descriptor(dex_file_index, corner_type_index)?;
        let left_is_corner = self.program.value_matches_type(&left, &corner_descriptor);
        let right_is_corner = self.program.value_matches_type(&right, &corner_descriptor);
        if left_is_corner && right_is_corner {
            let Some(left_convex) =
                self.read_intrinsic_instance_bool(dex_file_index, convex_field_index, &left)?
            else {
                return Ok(None);
            };
            let Some(right_convex) =
                self.read_intrinsic_instance_bool(dex_file_index, convex_field_index, &right)?
            else {
                return Ok(None);
            };
            if left_convex != right_convex {
                return Ok(Some(DexInvocationResult::Value(DexValue::Float(f32::MAX))));
            }
        }
        let Some((left_x, left_y)) = self.intrinsic_feature_representative_point(
            dex_file_index,
            &left,
            cubics_field_index,
            cubic_points_field_index,
        )?
        else {
            return Ok(None);
        };
        let Some((right_x, right_y)) = self.intrinsic_feature_representative_point(
            dex_file_index,
            &right,
            cubics_field_index,
            cubic_points_field_index,
        )?
        else {
            return Ok(None);
        };
        let delta_x = left_x - right_x;
        let delta_y = left_y - right_y;
        let distance = delta_x * delta_x + delta_y * delta_y;

        Ok(Some(DexInvocationResult::Value(DexValue::Float(distance))))
    }

    fn apply_measured_polygon_measure<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        measurer_arg: usize,
        polygon_arg: usize,
        polygon_features_field_index: u32,
        feature_cubics_field_index: u32,
        cubic_points_field_index: u32,
        corner_type_index: u32,
        center_x_field_index: u32,
        center_y_field_index: u32,
        measured_polygon_measurer_field_index: u32,
        measured_polygon_cubics_field_index: u32,
        measured_polygon_features_field_index: u32,
        measured_cubic_owner_field_index: u32,
        measured_cubic_cubic_field_index: u32,
        measured_cubic_size_field_index: u32,
        measured_cubic_start_field_index: u32,
        measured_cubic_end_field_index: u32,
        progress_feature_progress_field_index: u32,
        progress_feature_feature_field_index: u32,
        list_freeze_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        list_read_only_field_index: u32,
        list_mod_count_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(measurer) = invocation.argument_value(measurer_arg)? else {
            return Ok(None);
        };
        let Some(polygon) = invocation.argument_value(polygon_arg)? else {
            return Ok(None);
        };
        let Some(center_x) =
            self.read_intrinsic_instance_float(dex_file_index, center_x_field_index, &measurer)?
        else {
            return Ok(None);
        };
        let Some(center_y) =
            self.read_intrinsic_instance_float(dex_file_index, center_y_field_index, &measurer)?
        else {
            return Ok(None);
        };
        let Some(features_list) = self.read_intrinsic_instance_field(
            dex_file_index,
            polygon_features_field_index,
            &polygon,
        )?
        else {
            return Ok(None);
        };
        let Some(features) = self.read_intrinsic_list_values(
            dex_file_index,
            &features_list,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };

        let corner_descriptor = self
            .program
            .type_descriptor(dex_file_index, corner_type_index)?;
        let mut cubics = Vec::new();
        let mut feature_to_cubic = Vec::new();
        for feature in features {
            if !dex_value_is_object_like(&feature) {
                return Ok(None);
            }
            let is_corner = self
                .program
                .value_matches_type(&feature, &corner_descriptor);
            let Some(cubics_list) = self.read_intrinsic_instance_field(
                dex_file_index,
                feature_cubics_field_index,
                &feature,
            )?
            else {
                return Ok(None);
            };
            let Some(feature_cubics) = self.read_intrinsic_list_values(
                dex_file_index,
                &cubics_list,
                list_array_field_index,
                list_size_field_index,
            )?
            else {
                return Ok(None);
            };
            let representative_index = feature_cubics.len() / 2;
            for (index, cubic) in feature_cubics.into_iter().enumerate() {
                if !dex_value_is_object_like(&cubic) {
                    return Ok(None);
                }
                if is_corner && index == representative_index {
                    feature_to_cubic.push((cubics.len(), feature.clone()));
                }
                cubics.push(cubic);
            }
        }
        if cubics.is_empty() {
            return Ok(None);
        }

        let mut cubic_sizes = Vec::with_capacity(cubics.len());
        let mut cumulative = Vec::with_capacity(cubics.len() + 1);
        cumulative.push(0.0);
        let mut total = 0.0;
        for cubic in &cubics {
            let Some(values) =
                self.read_intrinsic_cubic_values(dex_file_index, cubic_points_field_index, cubic)?
            else {
                return Ok(None);
            };
            let size = measured_cubic_size(&values, center_x, center_y);
            if !size.is_finite() || size < 0.0 {
                return Ok(None);
            }
            total += size;
            if !total.is_finite() {
                return Ok(None);
            }
            cubic_sizes.push(size);
            cumulative.push(total);
        }
        if total <= 0.0 {
            return Ok(None);
        }
        let outline_progress = cumulative
            .into_iter()
            .map(|measure| measure / total)
            .collect::<Vec<_>>();

        let mut progress_features = Vec::with_capacity(feature_to_cubic.len());
        for (cubic_index, feature) in feature_to_cubic {
            let Some(start) = outline_progress.get(cubic_index).copied() else {
                return Ok(None);
            };
            let Some(end) = outline_progress.get(cubic_index + 1).copied() else {
                return Ok(None);
            };
            progress_features.push(IntrinsicProgressableFeature {
                progress: graphics_positive_remainder((start + end) / 2.0, 1.0),
                feature,
            });
        }

        let measured_polygon_descriptor = self
            .program
            .field_id(dex_file_index, measured_polygon_measurer_field_index)?
            .class_descriptor
            .clone();
        let measured_cubic_descriptor = self
            .program
            .field_id(dex_file_index, measured_cubic_cubic_field_index)?
            .class_descriptor
            .clone();
        let progress_feature_descriptor = self
            .program
            .field_id(dex_file_index, progress_feature_progress_field_index)?
            .class_descriptor
            .clone();
        let measured_polygon = self.program.allocate_object(measured_polygon_descriptor);

        let Some(progress_feature_values) = self.allocate_intrinsic_progress_features(
            dex_file_index,
            progress_feature_descriptor,
            progress_features,
            progress_feature_progress_field_index,
            progress_feature_feature_field_index,
        )?
        else {
            return Ok(None);
        };
        let Some(progress_feature_list) = self.allocate_intrinsic_list_builder(
            dex_file_index,
            list_freeze_method_index,
            list_array_field_index,
            list_size_field_index,
            list_read_only_field_index,
            list_mod_count_field_index,
            progress_feature_values,
        )?
        else {
            return Ok(None);
        };

        let Some(measured_cubics) =
            self.build_intrinsic_measured_cubics(&cubics, &cubic_sizes, &outline_progress)
        else {
            return Ok(None);
        };
        let Some(measured_cubic_values) = self.allocate_intrinsic_measured_cubics(
            dex_file_index,
            measured_cubic_descriptor,
            &measured_polygon,
            measured_cubics,
            measured_cubic_owner_field_index,
            measured_cubic_cubic_field_index,
            measured_cubic_size_field_index,
            measured_cubic_start_field_index,
            measured_cubic_end_field_index,
        )?
        else {
            return Ok(None);
        };
        let measured_cubics_list =
            self.allocate_intrinsic_array_list(measured_cubic_values.clone());

        if !self.write_intrinsic_instance_value(
            dex_file_index,
            measured_polygon_measurer_field_index,
            &measured_polygon,
            measurer,
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            measured_polygon_features_field_index,
            &measured_polygon,
            progress_feature_list,
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            measured_polygon_cubics_field_index,
            &measured_polygon,
            measured_cubics_list,
        )? {
            return Ok(None);
        }
        self.program
            .runtime
            .borrow_mut()
            .framework
            .collections
            .list_entries
            .insert(map_identity_key(&measured_polygon), measured_cubic_values);

        Ok(Some(DexInvocationResult::Value(measured_polygon)))
    }

    fn apply_rounded_polygon_constructor<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        features_arg: usize,
        center_x_arg: usize,
        center_y_arg: usize,
        features_field_index: u32,
        center_x_field_index: u32,
        center_y_field_index: u32,
        cubics_field_index: u32,
        feature_cubics_field_index: u32,
        cubic_points_field_index: u32,
        list_freeze_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        list_read_only_field_index: u32,
        list_mod_count_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(features_list) = invocation.argument_value(features_arg)? else {
            return Ok(None);
        };
        let Some(center_x) = invocation_float_argument(invocation, center_x_arg)? else {
            return Ok(None);
        };
        let Some(center_y) = invocation_float_argument(invocation, center_y_arg)? else {
            return Ok(None);
        };
        let Some(features) = self.read_intrinsic_list_values(
            dex_file_index,
            &features_list,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };
        let Some(cubics) = self.build_rounded_polygon_cubics(
            dex_file_index,
            &features,
            feature_cubics_field_index,
            cubic_points_field_index,
            list_array_field_index,
            list_size_field_index,
            center_x,
            center_y,
        )?
        else {
            return Ok(None);
        };
        if !rounded_polygon_cubics_are_contiguous(&cubics) {
            return Ok(None);
        }
        let cubic_values = cubics
            .iter()
            .map(|cubic| cubic.object.clone())
            .collect::<Vec<_>>();
        let Some(cubic_list) = self.allocate_intrinsic_list_builder(
            dex_file_index,
            list_freeze_method_index,
            list_array_field_index,
            list_size_field_index,
            list_read_only_field_index,
            list_mod_count_field_index,
            cubic_values,
        )?
        else {
            return Ok(None);
        };

        if !self.write_intrinsic_instance_value(
            dex_file_index,
            features_field_index,
            &receiver,
            features_list,
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            center_x_field_index,
            &receiver,
            DexValue::Float(center_x),
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            center_y_field_index,
            &receiver,
            DexValue::Float(center_y),
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            cubics_field_index,
            &receiver,
            cubic_list,
        )? {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Void))
    }

    fn apply_rounded_polygon_transform<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        resolved: &ResolvedMethod,
        invocation: &A,
        receiver_arg: usize,
        transformer_arg: usize,
        features_field_index: u32,
        center_x_field_index: u32,
        center_y_field_index: u32,
        feature_transform_method_index: u32,
        point_transform_method_index: u32,
        constructor_method_index: u32,
        list_freeze_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        list_read_only_field_index: u32,
        list_mod_count_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let Some(transformer) = invocation.argument_value(transformer_arg)? else {
            return Ok(None);
        };
        let Some(center_x) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            center_x_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(center_y) = self.read_intrinsic_instance_float(
            resolved.dex_file_index,
            center_y_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(features_list) = self.read_intrinsic_instance_field(
            resolved.dex_file_index,
            features_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(features) = self.read_intrinsic_list_values(
            resolved.dex_file_index,
            &features_list,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };
        let Some(transformed_center) = self.transform_intrinsic_packed_point(
            resolved.dex_file_index,
            &transformer,
            pack_float_pair(center_x, center_y),
            point_transform_method_index,
        )?
        else {
            return Ok(None);
        };
        let transformed_center_x = f32::from_bits(((transformed_center >> 32) as i32) as u32);
        let transformed_center_y = f32::from_bits((transformed_center as i32) as u32);

        let mut transformed_features = Vec::with_capacity(features.len());
        for feature in features {
            let Some(DexInvocationResult::Value(value)) = self.invoke_receiver_intrinsic_only(
                resolved.dex_file_index,
                feature_transform_method_index,
                DexInvokeKind::Virtual,
                vec![feature, transformer.clone()],
            )?
            else {
                return Ok(None);
            };
            if !dex_value_is_object_like(&value) {
                return Ok(None);
            }
            transformed_features.push(value);
        }
        let Some(transformed_features_list) = self.allocate_intrinsic_list_builder(
            resolved.dex_file_index,
            list_freeze_method_index,
            list_array_field_index,
            list_size_field_index,
            list_read_only_field_index,
            list_mod_count_field_index,
            transformed_features,
        )?
        else {
            return Ok(None);
        };
        let polygon = self
            .program
            .allocate_object(resolved.method.proto.return_type.clone());
        let constructor = self
            .program
            .method_id(resolved.dex_file_index, constructor_method_index)?;
        let Some(constructor_resolved) = self.program.resolve_exact_method(&constructor)? else {
            return Ok(None);
        };
        let Some(constructor_intrinsic) = self.program.method_intrinsic(&constructor_resolved)?
        else {
            return Ok(None);
        };
        let constructor_invocation = DexInvocation {
            kind: DexInvokeKind::Direct,
            range: false,
            method_index: constructor_method_index,
            argument_registers: Default::default(),
            arguments: smallvec::smallvec![
                polygon.clone(),
                transformed_features_list,
                DexValue::Float(transformed_center_x),
                DexValue::Float(transformed_center_y),
            ],
        };
        let Some(DexInvocationResult::Void) = self.apply_method_intrinsic(
            &constructor_resolved,
            constructor_intrinsic,
            &constructor_invocation,
        )?
        else {
            return Ok(None);
        };

        Ok(Some(DexInvocationResult::Value(polygon)))
    }

    fn apply_rounded_polygon_bounds<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        polygon_arg: usize,
        bounds_arg: usize,
        mask_arg: usize,
        cubics_field_index: u32,
        cubic_points_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(polygon) = invocation.argument_value(polygon_arg)? else {
            return Ok(None);
        };
        let Some(mask) = invocation_int_argument(invocation, mask_arg)? else {
            return Ok(None);
        };
        let bounds = if mask & 1 != 0 {
            self.program
                .allocate_filled_array("[F".to_owned(), vec![DexValue::Float(0.0); 4])
        } else {
            let Some(bounds) = invocation.argument_value(bounds_arg)? else {
                return Ok(None);
            };
            bounds
        };
        if value_class_descriptor(&bounds) != Some("[F") {
            return Ok(None);
        }
        if !matches!(self.program.array_length(&bounds), Some(length) if length >= 4) {
            return Ok(None);
        }
        let Some(cubics_list) =
            self.read_intrinsic_instance_field(dex_file_index, cubics_field_index, &polygon)?
        else {
            return Ok(None);
        };
        let Some(cubics) = self.read_intrinsic_runtime_list_values(&cubics_list) else {
            return Ok(None);
        };

        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN_POSITIVE;
        let mut max_y = f32::MIN_POSITIVE;
        for cubic in cubics {
            if !dex_value_is_object_like(&cubic) {
                return Ok(None);
            }
            let Some(values) =
                self.read_intrinsic_cubic_values(dex_file_index, cubic_points_field_index, &cubic)?
            else {
                return Ok(None);
            };
            let [left, top, right, bottom] = rounded_polygon_cubic_approximate_bounds(&values);
            min_x = intrinsic_math_min_float(min_x, left);
            min_y = intrinsic_math_min_float(min_y, top);
            max_x = intrinsic_math_max_float(max_x, right);
            max_y = intrinsic_math_max_float(max_y, bottom);
        }

        for (index, value) in [min_x, min_y, max_x, max_y].into_iter().enumerate() {
            let Some(index) = i32::try_from(index).ok() else {
                return Ok(None);
            };
            if self
                .program
                .write_array_value(&bounds, index, DexValue::Float(value))
                .is_none()
            {
                return Ok(None);
            }
        }

        Ok(Some(DexInvocationResult::Value(bounds)))
    }

    fn apply_rounded_polygon_normalized<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        bounds_method_index: u32,
        transformer_type_index: u32,
        transformer_constructor_method_index: u32,
        transform_method_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        let bounds_method = self
            .program
            .method_id(dex_file_index, bounds_method_index)?;
        let Some(bounds_resolved) = self.program.resolve_exact_method(&bounds_method)? else {
            return Ok(None);
        };
        let Some(bounds_intrinsic) = self.program.method_intrinsic(&bounds_resolved)? else {
            return Ok(None);
        };
        let bounds_invocation = DexInvocation {
            kind: DexInvokeKind::Static,
            range: false,
            method_index: bounds_method_index,
            argument_registers: Default::default(),
            arguments: smallvec::smallvec![receiver.clone(), DexValue::Null, DexValue::Int(1)],
        };
        let Some(DexInvocationResult::Value(bounds)) =
            self.apply_method_intrinsic(&bounds_resolved, bounds_intrinsic, &bounds_invocation)?
        else {
            return Ok(None);
        };
        let Some(left) = self
            .program
            .read_array_value(&bounds, 0)
            .and_then(|value| read_float_argument(&value))
        else {
            return Ok(None);
        };
        let Some(top) = self
            .program
            .read_array_value(&bounds, 1)
            .and_then(|value| read_float_argument(&value))
        else {
            return Ok(None);
        };
        let Some(right) = self
            .program
            .read_array_value(&bounds, 2)
            .and_then(|value| read_float_argument(&value))
        else {
            return Ok(None);
        };
        let Some(bottom) = self
            .program
            .read_array_value(&bounds, 3)
            .and_then(|value| read_float_argument(&value))
        else {
            return Ok(None);
        };
        let width = right - left;
        let height = bottom - top;
        let side = intrinsic_math_max_float(width, height);
        let offset_x = (side - width) / 2.0 - left;
        let offset_y = (side - height) / 2.0 - top;

        let transformer_descriptor = self
            .program
            .type_descriptor(dex_file_index, transformer_type_index)?;
        if !transformer_descriptor.starts_with('L') {
            return Ok(None);
        }
        let transformer = self.program.allocate_object(transformer_descriptor);
        let constructor = self
            .program
            .method_id(dex_file_index, transformer_constructor_method_index)?;
        let Some(constructor_resolved) = self.program.resolve_exact_method(&constructor)? else {
            return Ok(None);
        };
        let constructor_arguments = [
            transformer.clone(),
            DexValue::Float(offset_x),
            DexValue::Float(offset_y),
            DexValue::Float(side),
        ];
        let constructor_result = self.program.execute_method(
            None,
            &constructor_resolved,
            Some(&constructor_arguments),
            self.depth + 1,
        )?;
        match constructor_result {
            DexExecutionResult::Void => {}
            DexExecutionResult::Parked(execution) => {
                self.program.discard_parked_execution(&execution);
                return Err(WinedroidError::new(
                    "path transformer constructor parked without a guest-thread scheduler",
                ));
            }
            DexExecutionResult::Int(_)
            | DexExecutionResult::Value(_)
            | DexExecutionResult::Throw(_) => return Ok(None),
        }

        let transform_method = self
            .program
            .method_id(dex_file_index, transform_method_index)?;
        let Some(transform_resolved) = self.program.resolve_exact_method(&transform_method)? else {
            return Ok(None);
        };
        let Some(transform_intrinsic) = self.program.method_intrinsic(&transform_resolved)? else {
            return Ok(None);
        };
        let transform_invocation = DexInvocation {
            kind: DexInvokeKind::Virtual,
            range: false,
            method_index: transform_method_index,
            argument_registers: Default::default(),
            arguments: smallvec::smallvec![receiver, transformer],
        };

        self.apply_method_intrinsic(
            &transform_resolved,
            transform_intrinsic,
            &transform_invocation,
        )
    }

    fn build_rounded_polygon_cubics(
        &self,
        dex_file_index: usize,
        features: &[DexValue],
        feature_cubics_field_index: u32,
        cubic_points_field_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        center_x: f32,
        center_y: f32,
    ) -> Result<Option<Vec<IntrinsicCubicObject>>> {
        let mut first_feature_split_start = None;
        let mut first_feature_split_end = None;
        if let Some(first_feature) = features.first() {
            let Some(first_cubics) = self.read_intrinsic_feature_cubics(
                dex_file_index,
                first_feature,
                feature_cubics_field_index,
                cubic_points_field_index,
                list_array_field_index,
                list_size_field_index,
            )?
            else {
                return Ok(None);
            };
            if first_cubics.len() == 3 {
                let (start_values, end_values) = split_cubic_values(&first_cubics[1].values, 0.5);
                let Some(start_cubic) = self.allocate_intrinsic_cubic_object(
                    dex_file_index,
                    cubic_points_field_index,
                    start_values,
                )?
                else {
                    return Ok(None);
                };
                let Some(end_cubic) = self.allocate_intrinsic_cubic_object(
                    dex_file_index,
                    cubic_points_field_index,
                    end_values,
                )?
                else {
                    return Ok(None);
                };
                first_feature_split_start = Some(vec![first_cubics[0].clone(), start_cubic]);
                first_feature_split_end = Some(vec![end_cubic, first_cubics[2].clone()]);
            }
        }

        let mut first_cubic: Option<IntrinsicCubicObject> = None;
        let mut last_cubic: Option<IntrinsicCubicObject> = None;
        let mut cubics = Vec::new();
        for index in 0..=features.len() {
            let feature_cubics = if index == 0 && first_feature_split_end.is_some() {
                first_feature_split_end.clone().unwrap_or_default()
            } else if index == features.len() {
                let Some(split_start) = first_feature_split_start.clone() else {
                    break;
                };
                split_start
            } else {
                let Some(source_cubics) = self.read_intrinsic_feature_cubics(
                    dex_file_index,
                    &features[index],
                    feature_cubics_field_index,
                    cubic_points_field_index,
                    list_array_field_index,
                    list_size_field_index,
                )?
                else {
                    return Ok(None);
                };
                source_cubics
            };
            for cubic in feature_cubics {
                if rounded_polygon_cubic_zero_length(&cubic.values) {
                    if let Some(last) = last_cubic.take() {
                        let mut adjusted_values = last.values;
                        adjusted_values[6] = cubic.values[6];
                        adjusted_values[7] = cubic.values[7];
                        let Some(adjusted) = self.allocate_intrinsic_cubic_object(
                            dex_file_index,
                            cubic_points_field_index,
                            adjusted_values,
                        )?
                        else {
                            return Ok(None);
                        };
                        last_cubic = Some(adjusted);
                    }
                } else {
                    if let Some(last) = last_cubic.take() {
                        cubics.push(last);
                    }
                    if first_cubic.is_none() {
                        first_cubic = Some(cubic.clone());
                    }
                    last_cubic = Some(cubic);
                }
            }
        }

        if let (Some(last), Some(first)) = (last_cubic, first_cubic) {
            let closing_values = [
                last.values[0],
                last.values[1],
                last.values[2],
                last.values[3],
                last.values[4],
                last.values[5],
                first.values[0],
                first.values[1],
            ];
            let Some(closing) = self.allocate_intrinsic_cubic_object(
                dex_file_index,
                cubic_points_field_index,
                closing_values,
            )?
            else {
                return Ok(None);
            };
            cubics.push(closing);
        } else {
            let empty_values = [
                center_x, center_y, center_x, center_y, center_x, center_y, center_x, center_y,
            ];
            let Some(empty) = self.allocate_intrinsic_cubic_object(
                dex_file_index,
                cubic_points_field_index,
                empty_values,
            )?
            else {
                return Ok(None);
            };
            cubics.push(empty);
        }

        Ok(Some(cubics))
    }

    fn read_intrinsic_feature_cubics(
        &self,
        dex_file_index: usize,
        feature: &DexValue,
        feature_cubics_field_index: u32,
        cubic_points_field_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
    ) -> Result<Option<Vec<IntrinsicCubicObject>>> {
        if !dex_value_is_object_like(feature) {
            return Ok(None);
        }
        let Some(cubics_list) = self.read_intrinsic_instance_field(
            dex_file_index,
            feature_cubics_field_index,
            feature,
        )?
        else {
            return Ok(None);
        };
        let Some(cubics) = self.read_intrinsic_list_values(
            dex_file_index,
            &cubics_list,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };
        let mut values = Vec::with_capacity(cubics.len());
        for cubic in cubics {
            if !dex_value_is_object_like(&cubic) {
                return Ok(None);
            }
            let Some(cubic_values) =
                self.read_intrinsic_cubic_values(dex_file_index, cubic_points_field_index, &cubic)?
            else {
                return Ok(None);
            };
            values.push(IntrinsicCubicObject {
                object: cubic,
                values: cubic_values,
            });
        }

        Ok(Some(values))
    }

    fn intrinsic_feature_representative_point(
        &self,
        dex_file_index: usize,
        feature: &DexValue,
        feature_cubics_field_index: u32,
        cubic_points_field_index: u32,
    ) -> Result<Option<(f32, f32)>> {
        if !dex_value_is_object_like(feature) {
            return Ok(None);
        }
        let Some(cubics_list) = self.read_intrinsic_instance_field(
            dex_file_index,
            feature_cubics_field_index,
            feature,
        )?
        else {
            return Ok(None);
        };
        let Some(cubics) = self.read_intrinsic_runtime_list_values(&cubics_list) else {
            return Ok(None);
        };
        let Some(first) = cubics.first() else {
            return Ok(None);
        };
        let Some(last) = cubics.last() else {
            return Ok(None);
        };
        let Some(first_values) =
            self.read_intrinsic_cubic_values(dex_file_index, cubic_points_field_index, first)?
        else {
            return Ok(None);
        };
        let Some(last_values) =
            self.read_intrinsic_cubic_values(dex_file_index, cubic_points_field_index, last)?
        else {
            return Ok(None);
        };

        Ok(Some((
            (first_values[0] + last_values[6]) / 2.0,
            (first_values[1] + last_values[7]) / 2.0,
        )))
    }

    fn allocate_intrinsic_cubic_object(
        &self,
        dex_file_index: usize,
        cubic_points_field_index: u32,
        values: [f32; 8],
    ) -> Result<Option<IntrinsicCubicObject>> {
        let Some(object) =
            self.allocate_intrinsic_cubic(dex_file_index, cubic_points_field_index, values)?
        else {
            return Ok(None);
        };

        Ok(Some(IntrinsicCubicObject { object, values }))
    }

    fn build_intrinsic_measured_cubics(
        &self,
        cubics: &[DexValue],
        cubic_sizes: &[f32],
        outline_progress: &[f32],
    ) -> Option<Vec<IntrinsicMeasuredCubic>> {
        if cubics.len() != cubic_sizes.len() || outline_progress.len() != cubics.len() + 1 {
            return None;
        }
        let mut measured = Vec::new();
        let mut start_progress = 0.0;
        for index in 0..cubics.len() {
            let end_progress = outline_progress[index + 1];
            if end_progress - outline_progress[index] > 0.0001 {
                measured.push(IntrinsicMeasuredCubic {
                    cubic: cubics[index].clone(),
                    size: cubic_sizes[index],
                    start_progress,
                    end_progress,
                });
                start_progress = end_progress;
            }
        }
        let last = measured.last_mut()?;
        last.end_progress = 1.0;

        Some(measured)
    }

    fn allocate_intrinsic_progress_features(
        &self,
        dex_file_index: usize,
        progress_feature_descriptor: String,
        progress_features: Vec<IntrinsicProgressableFeature>,
        progress_field_index: u32,
        feature_field_index: u32,
    ) -> Result<Option<Vec<DexValue>>> {
        let mut values = Vec::with_capacity(progress_features.len());
        for progress_feature in progress_features {
            let object = self
                .program
                .allocate_object(progress_feature_descriptor.clone());
            if !self.write_intrinsic_instance_value(
                dex_file_index,
                progress_field_index,
                &object,
                DexValue::Float(progress_feature.progress),
            )? || !self.write_intrinsic_instance_value(
                dex_file_index,
                feature_field_index,
                &object,
                progress_feature.feature,
            )? {
                return Ok(None);
            }
            values.push(object);
        }

        Ok(Some(values))
    }

    fn allocate_intrinsic_measured_cubics(
        &self,
        dex_file_index: usize,
        measured_cubic_descriptor: String,
        owner: &DexValue,
        measured_cubics: Vec<IntrinsicMeasuredCubic>,
        owner_field_index: u32,
        cubic_field_index: u32,
        size_field_index: u32,
        start_field_index: u32,
        end_field_index: u32,
    ) -> Result<Option<Vec<DexValue>>> {
        let mut values = Vec::with_capacity(measured_cubics.len());
        for measured_cubic in measured_cubics {
            let object = self
                .program
                .allocate_object(measured_cubic_descriptor.clone());
            if !self.write_intrinsic_instance_value(
                dex_file_index,
                owner_field_index,
                &object,
                owner.clone(),
            )? || !self.write_intrinsic_instance_value(
                dex_file_index,
                cubic_field_index,
                &object,
                measured_cubic.cubic,
            )? || !self.write_intrinsic_instance_value(
                dex_file_index,
                size_field_index,
                &object,
                DexValue::Float(measured_cubic.size),
            )? || !self.write_intrinsic_instance_value(
                dex_file_index,
                start_field_index,
                &object,
                DexValue::Float(measured_cubic.start_progress),
            )? || !self.write_intrinsic_instance_value(
                dex_file_index,
                end_field_index,
                &object,
                DexValue::Float(measured_cubic.end_progress),
            )? {
                return Ok(None);
            }
            values.push(object);
        }

        Ok(Some(values))
    }

    fn allocate_intrinsic_array_list(&self, values: Vec<DexValue>) -> DexValue {
        let list = self
            .program
            .allocate_object("Ljava/util/ArrayList;".to_owned());
        self.program
            .runtime
            .borrow_mut()
            .framework
            .collections
            .list_entries
            .insert(map_identity_key(&list), values);

        list
    }

    fn transform_intrinsic_cubic_list(
        &self,
        dex_file_index: usize,
        cubics_list: &DexValue,
        transformer: &DexValue,
        cubic_transform_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
    ) -> Result<Option<Vec<DexValue>>> {
        let Some(cubics) = self.read_intrinsic_list_values(
            dex_file_index,
            cubics_list,
            list_array_field_index,
            list_size_field_index,
        )?
        else {
            return Ok(None);
        };

        let mut transformed = Vec::with_capacity(cubics.len());
        for cubic in cubics {
            let Some(DexInvocationResult::Value(value)) = self.invoke_receiver_intrinsic_only(
                dex_file_index,
                cubic_transform_method_index,
                DexInvokeKind::Virtual,
                vec![cubic, transformer.clone()],
            )?
            else {
                return Ok(None);
            };
            if !dex_value_is_object_like(&value) {
                return Ok(None);
            }
            transformed.push(value);
        }

        Ok(Some(transformed))
    }

    fn read_intrinsic_list_values(
        &self,
        dex_file_index: usize,
        list: &DexValue,
        list_array_field_index: u32,
        list_size_field_index: u32,
    ) -> Result<Option<Vec<DexValue>>> {
        let list_key = map_identity_key(list);
        {
            let runtime = self.program.runtime.borrow();
            if let Some(values) = runtime.framework.collections.list_entries.get(&list_key) {
                return Ok(Some(values.clone()));
            }
        }

        let Some(size) =
            self.read_intrinsic_instance_int(dex_file_index, list_size_field_index, list)?
        else {
            return Ok(None);
        };
        let Some(size) = usize::try_from(size).ok() else {
            return Ok(None);
        };
        let Some(array) =
            self.read_intrinsic_instance_field(dex_file_index, list_array_field_index, list)?
        else {
            return Ok(None);
        };
        let Some(array_descriptor) = value_class_descriptor(&array) else {
            return Ok(None);
        };
        if !array_descriptor.starts_with("[L") {
            return Ok(None);
        }
        let runtime = self.program.runtime.borrow();
        let Some(values) = runtime.heap.array_entries.get_by_value(&array) else {
            return Ok(None);
        };
        if size > values.len() {
            return Ok(None);
        }

        Ok(values.slice_to_dex_values(0..size))
    }

    fn read_intrinsic_runtime_list_values(&self, list: &DexValue) -> Option<Vec<DexValue>> {
        let list_key = map_identity_key(list);
        self.program
            .runtime
            .borrow()
            .framework
            .collections
            .list_entries
            .get(&list_key)
            .cloned()
    }

    fn allocate_intrinsic_list_builder(
        &self,
        dex_file_index: usize,
        list_freeze_method_index: u32,
        list_array_field_index: u32,
        list_size_field_index: u32,
        list_read_only_field_index: u32,
        list_mod_count_field_index: u32,
        values: Vec<DexValue>,
    ) -> Result<Option<DexValue>> {
        let list_descriptor = self
            .program
            .method_id(dex_file_index, list_freeze_method_index)?
            .proto
            .return_type
            .clone();
        if !list_descriptor.starts_with('L') {
            return Ok(None);
        }
        let array_field = self
            .program
            .field_id(dex_file_index, list_array_field_index)?;
        if !array_field.type_descriptor.starts_with("[L") {
            return Ok(None);
        }
        let Some(size) = i32::try_from(values.len()).ok() else {
            return Ok(None);
        };
        let array = self
            .program
            .allocate_filled_array(array_field.type_descriptor.clone(), values.clone());
        let list = self.program.allocate_object(list_descriptor);
        if !self.write_intrinsic_instance_value(
            dex_file_index,
            list_array_field_index,
            &list,
            array,
        )? || !self.write_intrinsic_instance_int(
            dex_file_index,
            list_size_field_index,
            &list,
            size,
        )? || !self.write_intrinsic_instance_value(
            dex_file_index,
            list_read_only_field_index,
            &list,
            DexValue::Int(1),
        )? || !self.write_intrinsic_instance_int(
            dex_file_index,
            list_mod_count_field_index,
            &list,
            0,
        )? {
            return Ok(None);
        }
        self.program
            .runtime
            .borrow_mut()
            .framework
            .collections
            .list_entries
            .insert(map_identity_key(&list), values);

        Ok(Some(list))
    }

    fn transform_intrinsic_packed_point(
        &self,
        dex_file_index: usize,
        transformer: &DexValue,
        packed: i64,
        transform_method_index: u32,
    ) -> Result<Option<i64>> {
        let x = f32::from_bits(((packed >> 32) as i32) as u32);
        let y = f32::from_bits((packed as i32) as u32);
        let Some(DexInvocationResult::Value(DexValue::Long(transformed))) = self
            .invoke_receiver_intrinsic_only(
                dex_file_index,
                transform_method_index,
                DexInvokeKind::Interface,
                vec![transformer.clone(), DexValue::Float(x), DexValue::Float(y)],
            )?
        else {
            return Ok(None);
        };

        Ok(Some(transformed))
    }

    fn read_intrinsic_cubic_values(
        &self,
        dex_file_index: usize,
        cubic_points_field_index: u32,
        cubic: &DexValue,
    ) -> Result<Option<[f32; 8]>> {
        let Some(values) = self.read_intrinsic_float_array_prefix(
            dex_file_index,
            cubic_points_field_index,
            cubic,
            8,
        )?
        else {
            return Ok(None);
        };
        let Ok(values) = <[f32; 8]>::try_from(values) else {
            return Ok(None);
        };

        Ok(Some(values))
    }

    fn write_intrinsic_instance_value(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        value: DexValue,
    ) -> Result<bool> {
        let resolved = self
            .program
            .resolved_instance_field(dex_file_index, field_index)?;
        let (field, signature) = match &resolved {
            Some(resolved) => (Rc::clone(&resolved.field), Rc::clone(&resolved.signature)),
            None => self
                .program
                .field_id_and_signature(dex_file_index, field_index)?,
        };
        if !intrinsic_value_matches_field_descriptor(&field.type_descriptor, &value) {
            return Ok(false);
        }

        match &resolved {
            Some(resolved) => self
                .program
                .write_stored_instance_field_resolved(resolved, object, value),
            None => Ok(self.program.write_stored_instance_field_ic(
                dex_file_index,
                field_index,
                object,
                &signature,
                value,
            )),
        }
    }

    fn apply_object_array_gap_insert<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        index_arg: usize,
        count_arg: usize,
        array_field_index: u32,
        size_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_) | DexValue::Reference(_)) {
            return Ok(None);
        }
        let Some(index) = invocation_int_argument(invocation, index_arg)? else {
            return Ok(None);
        };
        let Some(count) = invocation_int_argument(invocation, count_arg)? else {
            return Ok(None);
        };
        let Some(size) = self
            .read_intrinsic_instance_field(dex_file_index, size_field_index, &receiver)?
            .and_then(|value| read_int_argument(&value))
        else {
            return Ok(None);
        };
        let Some(new_size) = size.checked_add(count) else {
            return Ok(None);
        };
        if index < 0 || count < 0 || index > size || new_size < 0 {
            return Ok(None);
        }
        let Some(mut array) =
            self.read_intrinsic_instance_field(dex_file_index, array_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(array_descriptor) = value_class_descriptor(&array).map(str::to_owned) else {
            return Ok(None);
        };
        if !array_descriptor.starts_with("[L") {
            return Ok(None);
        }
        let array_field = self.program.field_id(dex_file_index, array_field_index)?;
        let size_field = self.program.field_id(dex_file_index, size_field_index)?;

        let index = usize::try_from(index).ok();
        let count = usize::try_from(count).ok();
        let size = usize::try_from(size).ok();
        let new_size = usize::try_from(new_size).ok();
        let (Some(index), Some(count), Some(size), Some(new_size)) = (index, count, size, new_size)
        else {
            return Ok(None);
        };

        let capacity = {
            let runtime = self.program.runtime.borrow();
            runtime
                .heap
                .array_entries
                .get_by_value(&array)
                .map(RuntimeArray::len)
        };
        let Some(capacity) = capacity else {
            return Ok(None);
        };
        if size > capacity || new_size > i32::MAX as usize {
            return Ok(None);
        }
        if new_size > capacity {
            let Some(new_capacity) = grown_object_array_capacity(capacity, new_size) else {
                return Ok(None);
            };
            let copied = {
                let runtime = self.program.runtime.borrow();
                let Some(values) = runtime.heap.array_entries.get_by_value(&array) else {
                    return Ok(None);
                };
                let mut copied = values.to_dex_values();
                copied.resize(new_capacity, DexValue::Null);
                copied
            };
            let new_array = self.program.allocate_filled_array(array_descriptor, copied);
            if !self
                .program
                .write_stored_instance_field(&receiver, &array_field, new_array.clone())
            {
                return Ok(None);
            }
            array = new_array;
        }

        {
            let mut runtime = self.program.runtime.borrow_mut();
            let Some(values) = runtime.heap.array_entries.get_by_value_mut(&array) else {
                return Ok(None);
            };
            if new_size > values.len() || size > values.len() || index > size {
                return Ok(None);
            }
            if count > 0 {
                values.copy_within(index..size, index + count);
            }
        }

        if !self.program.write_stored_instance_field(
            &receiver,
            &size_field,
            DexValue::Int(i32::try_from(new_size).unwrap_or(i32::MAX)),
        ) {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Void))
    }

    // cite: libcore AbstractList.java#modCount
    // cite: libcore Arrays.java#copyOf
    fn apply_object_array_append<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        value_arg: usize,
        array_field_index: u32,
        size_field_index: u32,
        read_only_field_index: u32,
        mod_count_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_)) {
            return Ok(None);
        }
        let Some(value) = invocation.argument_value(value_arg)? else {
            return Ok(None);
        };
        let Some(read_only) =
            self.read_intrinsic_instance_bool(dex_file_index, read_only_field_index, &receiver)?
        else {
            return Ok(None);
        };
        if read_only {
            return Ok(None);
        }
        let Some(size) =
            self.read_intrinsic_instance_int(dex_file_index, size_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(mod_count) =
            self.read_intrinsic_instance_int(dex_file_index, mod_count_field_index, &receiver)?
        else {
            return Ok(None);
        };
        if size < 0 {
            return Ok(None);
        }
        let Some(new_size) = size.checked_add(1) else {
            return Ok(None);
        };
        let Some(size_usize) = usize::try_from(size).ok() else {
            return Ok(None);
        };
        let Some(new_size_usize) = usize::try_from(new_size).ok() else {
            return Ok(None);
        };
        let Some(mut array) =
            self.read_intrinsic_instance_field(dex_file_index, array_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(array_descriptor) = value_class_descriptor(&array).map(str::to_owned) else {
            return Ok(None);
        };
        if !array_descriptor.starts_with("[L") {
            return Ok(None);
        }
        let capacity = {
            let runtime = self.program.runtime.borrow();
            runtime
                .heap
                .array_entries
                .get_by_value(&array)
                .map(RuntimeArray::len)
        };
        let Some(capacity) = capacity else {
            return Ok(None);
        };
        if size_usize > capacity || new_size_usize > i32::MAX as usize {
            return Ok(None);
        }
        if new_size_usize > capacity {
            let Some(new_capacity) = grown_object_array_capacity(capacity, new_size_usize) else {
                return Ok(None);
            };
            let copied = {
                let runtime = self.program.runtime.borrow();
                let Some(values) = runtime.heap.array_entries.get_by_value(&array) else {
                    return Ok(None);
                };
                let mut copied = values.to_dex_values();
                copied.resize(new_capacity, DexValue::Null);
                copied
            };
            let new_array = self.program.allocate_filled_array(array_descriptor, copied);
            let array_field = self.program.field_id(dex_file_index, array_field_index)?;
            if !self
                .program
                .write_stored_instance_field(&receiver, &array_field, new_array.clone())
            {
                return Ok(None);
            }
            array = new_array;
        }
        if self
            .program
            .write_array_value(&array, size, value)
            .is_none()
        {
            return Ok(None);
        }
        let Some(new_mod_count) = mod_count.checked_add(1) else {
            return Ok(None);
        };
        if !self.write_intrinsic_instance_int(
            dex_file_index,
            mod_count_field_index,
            &receiver,
            new_mod_count,
        )? {
            return Ok(None);
        }
        if !self.write_intrinsic_instance_int(
            dex_file_index,
            size_field_index,
            &receiver,
            new_size,
        )? {
            return Ok(None);
        }

        Ok(Some(DexInvocationResult::Value(DexValue::Int(1))))
    }

    // cite: androidx SlotTable.kt#insertSlots, moveSlotGapTo
    // cite: libcore System.java#arraycopy
    fn apply_slot_object_gap_ensure<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        count_arg: usize,
        anchor_arg: usize,
        slot_index_field_index: u32,
        slot_limit_field_index: u32,
        object_array_field_index: u32,
        object_gap_start_field_index: u32,
        object_gap_size_field_index: u32,
        object_anchor_field_index: u32,
        group_array_field_index: u32,
        group_gap_start_field_index: u32,
        group_gap_size_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_) | DexValue::Reference(_)) {
            return Ok(None);
        }
        let Some(count) = invocation_int_argument(invocation, count_arg)? else {
            return Ok(None);
        };
        let Some(anchor) = invocation_int_argument(invocation, anchor_arg)? else {
            return Ok(None);
        };
        let Some(()) = self.ensure_slot_object_gap_for_receiver(
            dex_file_index,
            &receiver,
            count,
            anchor,
            slot_index_field_index,
            slot_limit_field_index,
            object_array_field_index,
            object_gap_start_field_index,
            object_gap_size_field_index,
            object_anchor_field_index,
            group_array_field_index,
            group_gap_start_field_index,
            group_gap_size_field_index,
        )?
        else {
            return Ok(None);
        };

        Ok(Some(DexInvocationResult::Void))
    }

    fn ensure_slot_object_gap_for_receiver(
        &self,
        dex_file_index: usize,
        receiver: &DexValue,
        count: i32,
        anchor: i32,
        slot_index_field_index: u32,
        slot_limit_field_index: u32,
        object_array_field_index: u32,
        object_gap_start_field_index: u32,
        object_gap_size_field_index: u32,
        object_anchor_field_index: u32,
        group_array_field_index: u32,
        group_gap_start_field_index: u32,
        group_gap_size_field_index: u32,
    ) -> Result<Option<()>> {
        if count <= 0 {
            return Ok(Some(()));
        }
        let Some(slot_index) =
            self.read_intrinsic_instance_int(dex_file_index, slot_index_field_index, receiver)?
        else {
            return Ok(None);
        };

        let Some(()) = self.apply_slot_object_gap_move(
            dex_file_index,
            receiver,
            slot_index,
            anchor,
            object_array_field_index,
            object_gap_start_field_index,
            object_gap_size_field_index,
            object_anchor_field_index,
            group_array_field_index,
            group_gap_start_field_index,
            group_gap_size_field_index,
        )?
        else {
            return Ok(None);
        };

        let Some(object_gap_start) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_start_field_index,
            receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(mut object_gap_size) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_size_field_index,
            receiver,
        )?
        else {
            return Ok(None);
        };
        if object_gap_start < 0 || object_gap_size < 0 {
            return Ok(None);
        }

        if object_gap_size < count {
            let Some(object_array) = self.read_intrinsic_instance_field(
                dex_file_index,
                object_array_field_index,
                receiver,
            )?
            else {
                return Ok(None);
            };
            let Some(array_descriptor) = value_class_descriptor(&object_array).map(str::to_owned)
            else {
                return Ok(None);
            };
            if !array_descriptor.starts_with("[L") {
                return Ok(None);
            }
            let copied = {
                let runtime = self.program.runtime.borrow();
                let Some(values) = runtime.heap.array_entries.get_by_value(&object_array) else {
                    return Ok(None);
                };
                let capacity = values.len();
                let gap_start = usize::try_from(object_gap_start).ok();
                let gap_size = usize::try_from(object_gap_size).ok();
                let count = usize::try_from(count).ok();
                let (Some(gap_start), Some(gap_size), Some(count)) = (gap_start, gap_size, count)
                else {
                    return Ok(None);
                };
                if gap_start > capacity || gap_size > capacity || gap_start + gap_size > capacity {
                    return Ok(None);
                }
                let live = capacity - gap_size;
                let Some(double_capacity) = capacity.checked_mul(2) else {
                    return Ok(None);
                };
                let Some(needed) = live.checked_add(count) else {
                    return Ok(None);
                };
                let new_capacity = double_capacity.max(needed).max(32);
                let new_gap_size = new_capacity - live;
                let tail_start = gap_start + gap_size;
                let tail_target = gap_start + new_gap_size;
                let mut copied = vec![DexValue::Null; new_capacity];
                for index in 0..gap_start {
                    let Some(val) = values.get_value(index) else {
                        return Ok(None);
                    };
                    copied[index] = val;
                }
                for source in tail_start..capacity {
                    let Some(val) = values.get_value(source) else {
                        return Ok(None);
                    };
                    copied[tail_target + (source - tail_start)] = val;
                }
                let Some(new_gap_size) = i32::try_from(new_gap_size).ok() else {
                    return Ok(None);
                };
                object_gap_size = new_gap_size;
                copied
            };
            let new_array = self.program.allocate_filled_array(array_descriptor, copied);
            let object_array_field = self
                .program
                .field_id(dex_file_index, object_array_field_index)?;
            if !self
                .program
                .write_stored_instance_field(receiver, &object_array_field, new_array)
            {
                return Ok(None);
            }
        }

        let Some(slot_limit) =
            self.read_intrinsic_instance_int(dex_file_index, slot_limit_field_index, receiver)?
        else {
            return Ok(None);
        };
        if slot_limit >= object_gap_start {
            let Some(new_slot_limit) = slot_limit.checked_add(count) else {
                return Ok(None);
            };
            if !self.write_intrinsic_instance_int(
                dex_file_index,
                slot_limit_field_index,
                receiver,
                new_slot_limit,
            )? {
                return Ok(None);
            }
        }
        let Some(new_gap_start) = object_gap_start.checked_add(count) else {
            return Ok(None);
        };
        let Some(new_gap_size) = object_gap_size.checked_sub(count) else {
            return Ok(None);
        };
        if !self.write_intrinsic_instance_int(
            dex_file_index,
            object_gap_start_field_index,
            receiver,
            new_gap_start,
        )? {
            return Ok(None);
        }
        if !self.write_intrinsic_instance_int(
            dex_file_index,
            object_gap_size_field_index,
            receiver,
            new_gap_size,
        )? {
            return Ok(None);
        }

        Ok(Some(()))
    }

    fn apply_slot_object_update<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        value_arg: usize,
        insert_count_field_index: u32,
        insert_anchor_field_index: u32,
        slot_index_field_index: u32,
        slot_limit_field_index: u32,
        object_array_field_index: u32,
        object_gap_start_field_index: u32,
        object_gap_size_field_index: u32,
        object_anchor_field_index: u32,
        group_array_field_index: u32,
        group_gap_start_field_index: u32,
        group_gap_size_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_) | DexValue::Reference(_)) {
            return Ok(None);
        }
        let Some(value) = invocation.argument_value(value_arg)? else {
            return Ok(None);
        };
        let Some(insert_count) =
            self.read_intrinsic_instance_int(dex_file_index, insert_count_field_index, &receiver)?
        else {
            return Ok(None);
        };

        if insert_count > 0 {
            let Some(insert_anchor) = self.read_intrinsic_instance_int(
                dex_file_index,
                insert_anchor_field_index,
                &receiver,
            )?
            else {
                return Ok(None);
            };
            let Some(()) = self.ensure_slot_object_gap_for_receiver(
                dex_file_index,
                &receiver,
                1,
                insert_anchor,
                slot_index_field_index,
                slot_limit_field_index,
                object_array_field_index,
                object_gap_start_field_index,
                object_gap_size_field_index,
                object_anchor_field_index,
                group_array_field_index,
                group_gap_start_field_index,
                group_gap_size_field_index,
            )?
            else {
                return Ok(None);
            };
        }

        let Some(current_slot) =
            self.read_intrinsic_instance_int(dex_file_index, slot_index_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(slot_limit) =
            self.read_intrinsic_instance_int(dex_file_index, slot_limit_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(new_current_slot) = current_slot.checked_add(1) else {
            return Ok(None);
        };
        if current_slot < 0 || new_current_slot > slot_limit {
            return Ok(None);
        }
        let Some(object_gap_start) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_start_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(object_gap_size) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_size_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        if object_gap_start < 0 || object_gap_size < 0 {
            return Ok(None);
        }
        let Some(object_array) = self.read_intrinsic_instance_field(
            dex_file_index,
            object_array_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(object_descriptor) = value_class_descriptor(&object_array) else {
            return Ok(None);
        };
        if !object_descriptor.starts_with("[L") {
            return Ok(None);
        }
        let gap_offset = if current_slot < object_gap_start {
            0
        } else {
            object_gap_size
        };
        let Some(slot_address) = current_slot
            .checked_add(gap_offset)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return Ok(None);
        };
        let old_value = {
            let runtime = self.program.runtime.borrow();
            let Some(values) = runtime.heap.array_entries.get_by_value(&object_array) else {
                return Ok(None);
            };
            let Some(old_value) = values.get_value(slot_address) else {
                return Ok(None);
            };
            old_value
        };

        if !self.write_intrinsic_instance_int(
            dex_file_index,
            slot_index_field_index,
            &receiver,
            new_current_slot,
        )? {
            return Ok(None);
        }
        {
            let mut runtime = self.program.runtime.borrow_mut();
            if !runtime
                .heap
                .array_entries
                .set_value_for_array(&object_array, slot_address, value)
            {
                return Ok(None);
            }
        }

        Ok(Some(DexInvocationResult::Value(old_value)))
    }

    fn apply_slot_object_gap_move(
        &self,
        dex_file_index: usize,
        receiver: &DexValue,
        gap_start: i32,
        anchor: i32,
        object_array_field_index: u32,
        object_gap_start_field_index: u32,
        object_gap_size_field_index: u32,
        object_anchor_field_index: u32,
        group_array_field_index: u32,
        group_gap_start_field_index: u32,
        group_gap_size_field_index: u32,
    ) -> Result<Option<()>> {
        let Some(gap_size) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_size_field_index,
            receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(old_gap_start) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_start_field_index,
            receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(old_anchor) =
            self.read_intrinsic_instance_int(dex_file_index, object_anchor_field_index, receiver)?
        else {
            return Ok(None);
        };
        let Some(group_gap_start) = self.read_intrinsic_instance_int(
            dex_file_index,
            group_gap_start_field_index,
            receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(group_gap_size) =
            self.read_intrinsic_instance_int(dex_file_index, group_gap_size_field_index, receiver)?
        else {
            return Ok(None);
        };
        if gap_start < 0
            || gap_size < 0
            || old_gap_start < 0
            || group_gap_start < 0
            || group_gap_size < 0
        {
            return Ok(None);
        }

        let Some(object_array) =
            self.read_intrinsic_instance_field(dex_file_index, object_array_field_index, receiver)?
        else {
            return Ok(None);
        };
        let Some(group_array) =
            self.read_intrinsic_instance_field(dex_file_index, group_array_field_index, receiver)?
        else {
            return Ok(None);
        };
        let Some(object_descriptor) = value_class_descriptor(&object_array) else {
            return Ok(None);
        };
        let Some(group_descriptor) = value_class_descriptor(&group_array) else {
            return Ok(None);
        };
        if !object_descriptor.starts_with("[L") || group_descriptor != "[I" {
            return Ok(None);
        }
        let (object_capacity, group_capacity) = {
            let runtime = self.program.runtime.borrow();
            let Some(object_values) = runtime.heap.array_entries.get_by_value(&object_array) else {
                return Ok(None);
            };
            let Some(group_values) = runtime.heap.array_entries.get_by_value(&group_array) else {
                return Ok(None);
            };
            (object_values.len(), group_values.len())
        };
        if group_capacity % 5 != 0 {
            return Ok(None);
        }
        let gap_start_usize = usize::try_from(gap_start).ok();
        let gap_size_usize = usize::try_from(gap_size).ok();
        let old_gap_start_usize = usize::try_from(old_gap_start).ok();
        let (Some(gap_start_usize), Some(gap_size_usize), Some(old_gap_start_usize)) =
            (gap_start_usize, gap_size_usize, old_gap_start_usize)
        else {
            return Ok(None);
        };
        if gap_start_usize > object_capacity
            || old_gap_start_usize > object_capacity
            || gap_size_usize > object_capacity
            || gap_start_usize + gap_size_usize > object_capacity
            || old_gap_start_usize + gap_size_usize > object_capacity
        {
            return Ok(None);
        }

        let live_groups = (group_capacity / 5).saturating_sub(group_gap_size as usize);
        let new_anchor = (anchor + 1).min(i32::try_from(live_groups).unwrap_or(i32::MAX));
        let object_live = object_capacity - gap_size_usize;

        let q_index = |index: i32| -> Option<usize> {
            let gap = if index < group_gap_start {
                0
            } else {
                group_gap_size
            };
            usize::try_from(index.checked_add(gap)?).ok()
        };
        let Some(group_gap_start_usize) = usize::try_from(group_gap_start).ok() else {
            return Ok(None);
        };
        let Some(group_gap_size_usize) = usize::try_from(group_gap_size).ok() else {
            return Ok(None);
        };
        let Some(object_live_i32) = i32::try_from(object_live).ok() else {
            return Ok(None);
        };

        let mut anchor_updates: Vec<(usize, i32)> = Vec::new();
        if old_anchor != new_anchor {
            if new_anchor < old_anchor {
                let Some(mut cursor) = q_index(new_anchor) else {
                    return Ok(None);
                };
                let Some(end) = q_index(old_anchor) else {
                    return Ok(None);
                };
                while cursor < end {
                    let Some(entry) = cursor.checked_mul(5).and_then(|entry| entry.checked_add(4))
                    else {
                        return Ok(None);
                    };
                    let Some(value) = self.read_int_array_entry(&group_array, entry) else {
                        return Ok(None);
                    };
                    if value < 0 {
                        return Ok(None);
                    }
                    let Some(updated) = object_live_i32
                        .checked_sub(value)
                        .and_then(|value| value.checked_add(1))
                        .and_then(|value| value.checked_neg())
                    else {
                        return Ok(None);
                    };
                    anchor_updates.push((entry, updated));
                    cursor += 1;
                    if cursor == group_gap_start_usize {
                        cursor += group_gap_size_usize;
                    }
                }
            } else {
                let Some(mut cursor) = q_index(old_anchor) else {
                    return Ok(None);
                };
                let Some(end) = q_index(new_anchor) else {
                    return Ok(None);
                };
                while cursor < end {
                    let Some(entry) = cursor.checked_mul(5).and_then(|entry| entry.checked_add(4))
                    else {
                        return Ok(None);
                    };
                    let Some(value) = self.read_int_array_entry(&group_array, entry) else {
                        return Ok(None);
                    };
                    if value >= 0 {
                        return Ok(None);
                    }
                    let Some(updated) = value
                        .checked_add(object_live_i32)
                        .and_then(|value| value.checked_add(1))
                    else {
                        return Ok(None);
                    };
                    anchor_updates.push((entry, updated));
                    cursor += 1;
                    if cursor == group_gap_start_usize {
                        cursor += group_gap_size_usize;
                    }
                }
            }
        }

        if gap_start_usize != old_gap_start_usize {
            let mut runtime = self.program.runtime.borrow_mut();
            let Some(values) = runtime.heap.array_entries.get_by_value_mut(&object_array) else {
                return Ok(None);
            };
            if gap_start_usize < old_gap_start_usize {
                values.copy_within(
                    gap_start_usize..old_gap_start_usize,
                    gap_start_usize + gap_size_usize,
                );
            } else {
                let source_start = old_gap_start_usize + gap_size_usize;
                let count = gap_start_usize - old_gap_start_usize;
                values.copy_within(source_start..(source_start + count), old_gap_start_usize);
            }
        }
        if !anchor_updates.is_empty() {
            let mut runtime = self.program.runtime.borrow_mut();
            let Some(values) = runtime.heap.array_entries.get_by_value_mut(&group_array) else {
                return Ok(None);
            };
            for (entry, updated) in anchor_updates {
                if !values.set_int(entry, updated) {
                    return Ok(None);
                }
            }
        }
        if old_anchor != new_anchor
            && !self.write_intrinsic_instance_int(
                dex_file_index,
                object_anchor_field_index,
                receiver,
                new_anchor,
            )?
        {
            return Ok(None);
        }
        if !self.write_intrinsic_instance_int(
            dex_file_index,
            object_gap_start_field_index,
            receiver,
            gap_start,
        )? {
            return Ok(None);
        }

        Ok(Some(()))
    }

    fn apply_slot_group_data_index<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        groups_arg: usize,
        address_arg: usize,
        group_array_field_index: u32,
        object_array_field_index: u32,
        object_gap_size_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_) | DexValue::Reference(_)) {
            return Ok(None);
        }
        let Some(groups) = invocation.argument_value(groups_arg)? else {
            return Ok(None);
        };
        let Some(address) = invocation_int_argument(invocation, address_arg)? else {
            return Ok(None);
        };
        if address < 0 {
            return Ok(None);
        }

        let Some(receiver_groups) =
            self.read_intrinsic_instance_field(dex_file_index, group_array_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(receiver_groups_descriptor) = value_class_descriptor(&receiver_groups) else {
            return Ok(None);
        };
        let Some(groups_descriptor) = value_class_descriptor(&groups) else {
            return Ok(None);
        };
        if receiver_groups_descriptor != "[I" || groups_descriptor != "[I" {
            return Ok(None);
        }
        let Some(object_array) = self.read_intrinsic_instance_field(
            dex_file_index,
            object_array_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(object_descriptor) = value_class_descriptor(&object_array) else {
            return Ok(None);
        };
        if !object_descriptor.starts_with("[L") {
            return Ok(None);
        }
        let Some(object_gap_size) = self.read_intrinsic_instance_int(
            dex_file_index,
            object_gap_size_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        if object_gap_size < 0 {
            return Ok(None);
        }

        let (capacity, used_slots) = {
            let runtime = self.program.runtime.borrow();
            let Some(receiver_group_values) =
                runtime.heap.array_entries.get_by_value(&receiver_groups)
            else {
                return Ok(None);
            };
            let Some(object_values) = runtime.heap.array_entries.get_by_value(&object_array) else {
                return Ok(None);
            };
            let Some(object_gap_size) = usize::try_from(object_gap_size).ok() else {
                return Ok(None);
            };
            if receiver_group_values.len() % 5 != 0 || object_gap_size > object_values.len() {
                return Ok(None);
            }
            (
                receiver_group_values.len() / 5,
                object_values.len() - object_gap_size,
            )
        };
        let Some(address) = usize::try_from(address).ok() else {
            return Ok(None);
        };
        if address >= capacity {
            let Some(used_slots) = i32::try_from(used_slots).ok() else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::Value(DexValue::Int(used_slots))));
        }

        let Some(entry) = address
            .checked_mul(5)
            .and_then(|entry| entry.checked_add(4))
        else {
            return Ok(None);
        };
        let Some(anchor) = self.read_int_array_entry(&groups, entry) else {
            return Ok(None);
        };
        let index = if anchor < 0 {
            let Some(used_slots) = i32::try_from(used_slots).ok() else {
                return Ok(None);
            };
            let Some(index) = used_slots
                .checked_add(anchor)
                .and_then(|value| value.checked_add(1))
            else {
                return Ok(None);
            };
            index
        } else {
            anchor
        };

        Ok(Some(DexInvocationResult::Value(DexValue::Int(index))))
    }

    fn apply_slot_group_size<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        group_array_field_index: u32,
        group_gap_size_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_) | DexValue::Reference(_)) {
            return Ok(None);
        }
        let Some(group_array) =
            self.read_intrinsic_instance_field(dex_file_index, group_array_field_index, &receiver)?
        else {
            return Ok(None);
        };
        let Some(group_descriptor) = value_class_descriptor(&group_array) else {
            return Ok(None);
        };
        if group_descriptor != "[I" {
            return Ok(None);
        }
        let Some(group_gap_size) = self.read_intrinsic_instance_int(
            dex_file_index,
            group_gap_size_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        if group_gap_size < 0 {
            return Ok(None);
        }
        let capacity = {
            let runtime = self.program.runtime.borrow();
            let Some(values) = runtime.heap.array_entries.get_by_value(&group_array) else {
                return Ok(None);
            };
            if values.len() % 5 != 0 {
                return Ok(None);
            }
            values.len() / 5
        };
        let Some(group_gap_size) = usize::try_from(group_gap_size).ok() else {
            return Ok(None);
        };
        if group_gap_size > capacity {
            return Ok(None);
        }
        let Some(size) = i32::try_from(capacity - group_gap_size).ok() else {
            return Ok(None);
        };

        Ok(Some(DexInvocationResult::Value(DexValue::Int(size))))
    }

    fn apply_slot_group_address<A: MethodIntrinsicArguments + ?Sized>(
        &self,
        dex_file_index: usize,
        invocation: &A,
        receiver_arg: usize,
        index_arg: usize,
        group_gap_start_field_index: u32,
        group_gap_size_field_index: u32,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver) = invocation.argument_value(receiver_arg)? else {
            return Ok(None);
        };
        if !matches!(receiver, DexValue::Object(_) | DexValue::Reference(_)) {
            return Ok(None);
        }
        let Some(index) = invocation_int_argument(invocation, index_arg)? else {
            return Ok(None);
        };
        let Some(group_gap_start) = self.read_intrinsic_instance_int(
            dex_file_index,
            group_gap_start_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        let Some(group_gap_size) = self.read_intrinsic_instance_int(
            dex_file_index,
            group_gap_size_field_index,
            &receiver,
        )?
        else {
            return Ok(None);
        };
        if group_gap_start < 0 || group_gap_size < 0 {
            return Ok(None);
        }
        let gap_offset = if index < group_gap_start {
            0
        } else {
            group_gap_size
        };
        let Some(address) = index.checked_add(gap_offset) else {
            return Ok(None);
        };

        Ok(Some(DexInvocationResult::Value(DexValue::Int(address))))
    }

    fn read_int_array_entry(&self, array: &DexValue, index: usize) -> Option<i32> {
        self.program
            .runtime
            .borrow()
            .heap
            .array_entries
            .get_by_value(array)?
            .get_int(index)
    }

    fn read_intrinsic_instance_field(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
    ) -> Result<Option<DexValue>> {
        let resolved = self
            .program
            .resolved_instance_field(dex_file_index, field_index)?;
        let (field, signature) = match &resolved {
            Some(resolved) => (Rc::clone(&resolved.field), Rc::clone(&resolved.signature)),
            None => self
                .program
                .field_id_and_signature(dex_file_index, field_index)?,
        };

        let stored_value = match &resolved {
            Some(resolved) => self
                .program
                .read_stored_instance_field_resolved(resolved, object)?,
            None => self.program.read_stored_instance_field_ic(
                dex_file_index,
                field_index,
                object,
                &signature,
            ),
        };
        if let Some(value) = stored_value {
            return Ok(Some(value));
        }

        if let Some(value) = self.program.read_bootstrap_instance_field(object, &field) {
            return Ok(Some(value));
        }

        Ok(resolved
            .as_ref()
            .and_then(|resolved| resolved.default_value.clone())
            .or_else(|| default_field_value(&field)))
    }

    fn read_intrinsic_instance_int(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
    ) -> Result<Option<i32>> {
        let Some(value) =
            self.read_intrinsic_instance_field(dex_file_index, field_index, object)?
        else {
            return Ok(None);
        };

        Ok(read_int_argument(&value))
    }

    fn read_intrinsic_instance_bool(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
    ) -> Result<Option<bool>> {
        let field = self.program.field_id(dex_file_index, field_index)?;
        if field.type_descriptor != "Z" {
            return Ok(None);
        }
        let Some(value) =
            self.read_intrinsic_instance_field(dex_file_index, field_index, object)?
        else {
            return Ok(None);
        };

        Ok(read_int_argument(&value).map(|value| value != 0))
    }

    fn write_intrinsic_instance_int(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        value: i32,
    ) -> Result<bool> {
        let resolved = self
            .program
            .resolved_instance_field(dex_file_index, field_index)?;
        let (field, signature) = match &resolved {
            Some(resolved) => (Rc::clone(&resolved.field), Rc::clone(&resolved.signature)),
            None => self
                .program
                .field_id_and_signature(dex_file_index, field_index)?,
        };
        if field.type_descriptor != "I" {
            return Ok(false);
        }

        match &resolved {
            Some(resolved) => self.program.write_stored_instance_field_resolved(
                resolved,
                object,
                DexValue::Int(value),
            ),
            None => Ok(self.program.write_stored_instance_field_ic(
                dex_file_index,
                field_index,
                object,
                &signature,
                DexValue::Int(value),
            )),
        }
    }

    fn read_intrinsic_instance_float(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
    ) -> Result<Option<f32>> {
        let Some(value) =
            self.read_intrinsic_instance_field(dex_file_index, field_index, object)?
        else {
            return Ok(None);
        };

        Ok(read_float_argument(&value))
    }

    fn read_intrinsic_float_vector_value(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        index: i32,
    ) -> Result<Option<f32>> {
        let Some(array) =
            self.read_intrinsic_instance_field(dex_file_index, field_index, object)?
        else {
            return Ok(None);
        };
        let Some(value) = self.program.read_array_value(&array, index) else {
            return Ok(None);
        };

        Ok(read_float_argument(&value))
    }

    fn read_intrinsic_static_float(
        &self,
        dex_file_index: usize,
        field_index: u32,
    ) -> Result<Option<f32>> {
        let field = self.program.field_id(dex_file_index, field_index)?;
        self.program
            .ensure_class_initialized_synchronously(&field.class_descriptor, self.depth)?;

        if let Some(value) = self.program.read_stored_static_field(&field) {
            return Ok(read_float_argument(&value));
        }

        if let Some(value) = bootstrap_static_field(&field) {
            return Ok(read_float_argument(&value));
        }

        Ok(default_field_value(&field)
            .as_ref()
            .and_then(read_float_argument))
    }

    fn read_intrinsic_float_array_prefix(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        count: i32,
    ) -> Result<Option<Vec<f32>>> {
        let Some(array) =
            self.read_intrinsic_instance_field(dex_file_index, field_index, object)?
        else {
            return Ok(None);
        };
        let mut values = Vec::with_capacity(count as usize);
        for index in 0..count {
            let Some(value) = self.program.read_array_value(&array, index) else {
                return Ok(None);
            };
            let Some(value) = read_float_argument(&value) else {
                return Ok(None);
            };
            values.push(value);
        }

        Ok(Some(values))
    }

    fn compute_cubic_float_array_point(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        t: f32,
    ) -> Result<Option<(f32, f32)>> {
        let Some(values) =
            self.read_intrinsic_float_array_prefix(dex_file_index, field_index, object, 8)?
        else {
            return Ok(None);
        };
        let inverse = 1.0 - t;
        let inverse_cubed = inverse * inverse * inverse;
        let three_t = 3.0 * t;
        let first_mid = three_t * inverse * inverse;
        let second_mid = three_t * t * inverse;
        let t_cubed = t * t * t;
        let x = (values[6] * t_cubed)
            + (values[4] * second_mid)
            + (values[2] * first_mid)
            + (values[0] * inverse_cubed);
        let y = (values[7] * t_cubed)
            + (values[5] * second_mid)
            + (values[3] * first_mid)
            + (values[1] * inverse_cubed);

        Ok(Some((x, y)))
    }
}
