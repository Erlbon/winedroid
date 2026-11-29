use super::super::*;

pub(in crate::dex_run) fn detect_method_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    if resolved
        .method
        .proto
        .descriptor_is("(Ljava/lang/Object;Ljava/lang/Object;)Z")
    {
        if let Some(intrinsic) =
            detect_object_equals_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(II)V") {
        if let Some((array_field_index, size_field_index)) =
            detect_object_array_gap_insert_shape(code)
        {
            return Ok(Some(MethodIntrinsic::ObjectArrayGapInsert {
                receiver_arg: 0,
                index_arg: 1,
                count_arg: 2,
                array_field_index,
                size_field_index,
            }));
        }
        if let Some(intrinsic) = detect_slot_object_gap_ensure_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
        if let Some(intrinsic) = detect_object_array_append_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved
        .method
        .proto
        .descriptor_is("(Ljava/util/AbstractList;FF)V")
    {
        if let Some(intrinsic) =
            detect_rounded_polygon_constructor_intrinsic(program, resolved, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.len() == 3
        && resolved.method.proto.parameters[0].starts_with('L')
        && resolved.method.proto.parameters[1] == "[F"
        && resolved.method.proto.parameters[2] == "I"
        && resolved.method.proto.return_type == "[F"
    {
        if let Some(intrinsic) = detect_rounded_polygon_bounds_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved
        .method
        .proto
        .descriptor_is("(Ljava/lang/Object;)Ljava/lang/Object;")
    {
        if let Some(intrinsic) = detect_slot_object_update_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("()I") {
        if let Some(intrinsic) = detect_slot_group_size_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(I)I") {
        if let Some(intrinsic) = detect_slot_group_address_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("([II)I") {
        if let Some(intrinsic) = detect_slot_group_data_index_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.len() == 1
        && resolved.method.proto.parameters[0].starts_with('L')
        && resolved.method.proto.return_type.starts_with('L')
    {
        if let Some(intrinsic) = detect_cubic_transform_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) = detect_feature_edge_transform_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) = detect_feature_corner_transform_intrinsic(program, resolved, code)?
        {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) =
            detect_rounded_polygon_transform_intrinsic(program, resolved, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.len() == 2
        && resolved
            .method
            .proto
            .parameters
            .iter()
            .all(|parameter| parameter.starts_with('L'))
        && resolved.method.proto.return_type.starts_with('L')
    {
        if let Some(intrinsic) = detect_measured_polygon_measure_intrinsic(program, resolved, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.len() == 2
        && resolved
            .method
            .proto
            .parameters
            .iter()
            .all(|parameter| parameter.starts_with('L'))
        && resolved.method.proto.return_type == "F"
    {
        if let Some(intrinsic) = detect_feature_distance_squared_intrinsic(program, resolved, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(FF)J") {
        if let Some(intrinsic) =
            detect_float_pack_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) =
            detect_affine_float_pack_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) =
            detect_matrix_point_transform_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(J)F") {
        if let Some(intrinsic) =
            detect_long_high_float_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) =
            detect_long_low_float_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.is_empty()
        && resolved.method.proto.return_type.starts_with('L')
    {
        if let Some(intrinsic) =
            detect_rounded_polygon_normalized_intrinsic(program, resolved, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.is_empty() {
        if let Some(intrinsic) = detect_instance_field_getter_intrinsic(
            program,
            resolved.dex_file_index,
            code,
            &resolved.method.proto.return_type,
        )? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("()F") {
        if let Some(intrinsic) = detect_float_array_getter_intrinsic(code) {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.return_type == "V"
        && resolved.method.proto.parameters.len() == 2
        && resolved.method.proto.parameters[1] == "I"
    {
        if let Some(intrinsic) =
            detect_float_array_pair_transform_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(FF)F") {
        if let Some(intrinsic) = detect_float_rem_add_rem_intrinsic(code) {
            return Ok(Some(intrinsic));
        }
        if let Some(intrinsic) =
            detect_float_atan2_normalize_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(FFF)F") {
        if let Some(intrinsic) = detect_float_lerp_intrinsic(code) {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(F)J") {
        if let Some(intrinsic) =
            detect_cubic_float_array_pack_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.parameters.len() == 1
        && resolved.method.proto.parameters[0] == "F"
        && resolved.method.proto.return_type.starts_with('L')
    {
        if let Some(intrinsic) = detect_measured_cubic_cut_intrinsic(program, resolved, code)? {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.descriptor_is("(F)F") {
        if let Some(intrinsic) =
            detect_path_angle_delta_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    if resolved.method.proto.return_type == "F"
        && resolved.method.proto.parameters.len() == 3
        && resolved.method.proto.parameters[0] == resolved.method.proto.parameters[1]
        && resolved.method.proto.parameters[2] == "F"
    {
        if let Some(intrinsic) =
            detect_circular_float_interpolation_intrinsic(program, resolved.dex_file_index, code)?
        {
            return Ok(Some(intrinsic));
        }
    }

    Ok(None)
}

pub(in crate::dex_run) fn detect_object_equals_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(method_index) = detect_object_equals_shape(code) else {
        return Ok(None);
    };
    if !method_ref_matches(
        program,
        dex_file_index,
        method_index,
        "Ljava/lang/Object;",
        "equals",
        "(Ljava/lang/Object;)Z",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::ObjectEquals {
        left_arg: 0,
        right_arg: 1,
    }))
}

// cite: art dex_instruction_list.h#IF_NEZ, CONST_4, INVOKE_VIRTUAL, MOVE_RESULT, RETURN
pub(in crate::dex_run) fn detect_object_equals_shape(code: &DexCodeItem) -> Option<u32> {
    let ins = &code.instructions;
    if code.registers_size != 2 || code.ins_size != 2 || ins.len() != 13 {
        return None;
    }
    if ins[0] != 0x0039
        || ins[1] != 0x0008
        || ins[2] != 0x0139
        || ins[3] != 0x0004
        || ins[4] != 0x1012
        || ins[5] != 0x000f
        || ins[6] != 0x0012
        || ins[7] != 0x000f
        || ins[8] != 0x206e
        || ins[10] != 0x0010
        || ins[11] != 0x000a
        || ins[12] != 0x000f
    {
        return None;
    }

    Some(u32::from(ins[9]))
}

pub(in crate::dex_run) fn detect_object_array_gap_insert_shape(
    code: &DexCodeItem,
) -> Option<(u32, u32)> {
    let ins = &code.instructions;
    if code.registers_size != 8 || code.ins_size != 3 || ins.len() != 65 {
        return None;
    }
    if ins[0] != 0x5052
        || ins[2] != 0x70b0
        || ins[3] != 0x003a
        || ins[4] != 0x0038
        || ins[5] != 0x5154
        || ins[7] != 0x1221
        || ins[8] != 0x2037
        || ins[16] != 0x033b
        || ins[42] != 0x505b
        || ins[44] != 0x5054
        || ins[46] != 0x5152
        || ins[48] != 0x0290
        || ins[50] != 0x5171
        || ins[51] != 0x0d61
        || ins[52] != 0x6200
        || ins[53] != 0x5652
        || ins[55] != 0x76b0
        || ins[56] != 0x5659
        || ins[58] != 0x000e
        || ins[64] != 0x0627
    {
        return None;
    }

    Some((u32::from(ins[6]), u32::from(ins[1])))
}

pub(in crate::dex_run) fn detect_object_array_append_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(fields) = detect_object_array_append_fields(program, resolved, code)? else {
        return Ok(None);
    };

    Ok(Some(MethodIntrinsic::ObjectArrayAppend {
        receiver_arg: 0,
        value_arg: 1,
        array_field_index: fields.array_field_index,
        size_field_index: fields.size_field_index,
        read_only_field_index: fields.read_only_field_index,
        mod_count_field_index: fields.mod_count_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct ObjectArrayAppendFields {
    pub(in crate::dex_run) array_field_index: u32,
    pub(in crate::dex_run) size_field_index: u32,
    pub(in crate::dex_run) read_only_field_index: u32,
    pub(in crate::dex_run) mod_count_field_index: u32,
}

pub(in crate::dex_run) fn detect_object_array_append_fields(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<ObjectArrayAppendFields>> {
    let Some(shape) = detect_object_array_append_shape(code) else {
        return Ok(None);
    };
    let mutability_method =
        program.method_id(resolved.dex_file_index, shape.mutability_method_index)?;
    if mutability_method.class_descriptor != resolved.method.class_descriptor
        || !mutability_method.proto.descriptor_is("()V")
    {
        return Ok(None);
    }
    let Some(mutability_resolved) = program.resolve_exact_method(&mutability_method)? else {
        return Ok(None);
    };
    let mutability_code = program.code_item(&mutability_resolved)?;
    let Some(read_only_field_index) = detect_object_array_mutability_check_shape(&mutability_code)
    else {
        return Ok(None);
    };
    let grow_method = program.method_id(resolved.dex_file_index, shape.grow_method_index)?;
    if grow_method.class_descriptor != resolved.method.class_descriptor
        || !grow_method.proto.descriptor_is("(II)V")
    {
        return Ok(None);
    }
    let Some(grow_resolved) = program.resolve_exact_method(&grow_method)? else {
        return Ok(None);
    };
    let grow_code = program.code_item(&grow_resolved)?;
    let Some((array_field_index, size_field_index)) =
        detect_object_array_gap_insert_shape(&grow_code)
    else {
        return Ok(None);
    };
    if array_field_index != shape.array_field_index || size_field_index != shape.size_field_index {
        return Ok(None);
    }
    if !field_ref_type_matches(program, resolved.dex_file_index, size_field_index, "I")?
        || !field_ref_type_matches(program, resolved.dex_file_index, read_only_field_index, "Z")?
    {
        return Ok(None);
    }
    let array_field = program.field_id(resolved.dex_file_index, array_field_index)?;
    if !array_field.type_descriptor.starts_with("[L") {
        return Ok(None);
    }
    let mod_count_field = program.field_id(resolved.dex_file_index, shape.mod_count_field_index)?;
    if mod_count_field.class_descriptor != "Ljava/util/AbstractList;"
        || mod_count_field.name != "modCount"
        || mod_count_field.type_descriptor != "I"
    {
        return Ok(None);
    }

    Ok(Some(ObjectArrayAppendFields {
        array_field_index,
        size_field_index,
        read_only_field_index,
        mod_count_field_index: shape.mod_count_field_index,
    }))
}

pub(in crate::dex_run) fn detect_object_array_append_fields_from_method_ref(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
) -> Result<Option<ObjectArrayAppendFields>> {
    let method = program.method_id(dex_file_index, method_index)?;
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    detect_object_array_append_fields(program, &resolved, &code)
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct ObjectArrayAppendShape {
    pub(in crate::dex_run) mutability_method_index: u32,
    pub(in crate::dex_run) grow_method_index: u32,
    pub(in crate::dex_run) array_field_index: u32,
    pub(in crate::dex_run) size_field_index: u32,
    pub(in crate::dex_run) mod_count_field_index: u32,
}

pub(in crate::dex_run) fn detect_object_array_append_shape(
    code: &DexCodeItem,
) -> Option<ObjectArrayAppendShape> {
    let ins = &code.instructions;
    if code.registers_size != 5 || code.ins_size != 2 || code.outs_size != 3 || ins.len() != 19 {
        return None;
    }
    if ins[0] != 0x106e
        || ins[3] != 0x3052
        || ins[5] != 0x3152
        || ins[7] != 0x1212
        || ins[8] != 0x21b0
        || ins[9] != 0x3159
        || ins[11] != 0x306e
        || ins[14] != 0x3154
        || ins[16] != 0x044d
        || ins[17] != 0x0001
        || ins[18] != 0x020f
        || ins[6] != ins[10]
    {
        return None;
    }

    Some(ObjectArrayAppendShape {
        mutability_method_index: u32::from(ins[1]),
        grow_method_index: u32::from(ins[12]),
        array_field_index: u32::from(ins[15]),
        size_field_index: u32::from(ins[4]),
        mod_count_field_index: u32::from(ins[6]),
    })
}

pub(in crate::dex_run) fn detect_object_array_mutability_check_shape(
    code: &DexCodeItem,
) -> Option<u32> {
    let ins = &code.instructions;
    if code.registers_size != 2 || code.ins_size != 1 || code.outs_size != 1 || ins.len() != 11 {
        return None;
    }
    if ins[0] != 0x1055
        || ins[2] != 0x0039
        || ins[3] != 0x0003
        || ins[4] != 0x000e
        || ins[5] != 0x0022
        || ins[7] != 0x1070
        || ins[9] != 0x0000
        || ins[10] != 0x0027
    {
        return None;
    }

    Some(u32::from(ins[1]))
}

pub(in crate::dex_run) fn detect_slot_object_gap_ensure_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some((
        slot_index_field_index,
        object_gap_start_field_index,
        object_gap_size_field_index,
        object_array_field_index,
        slot_limit_field_index,
        move_method_index,
    )) = detect_slot_object_gap_ensure_shape(code)
    else {
        return Ok(None);
    };
    let move_method = program.method_id(resolved.dex_file_index, move_method_index)?;
    if move_method.class_descriptor != resolved.method.class_descriptor
        || !move_method.proto.descriptor_is("(II)V")
    {
        return Ok(None);
    }
    let Some(move_resolved) = program.resolve_exact_method(&move_method)? else {
        return Ok(None);
    };
    let move_code = program.code_item(&move_resolved)?;
    let Some(move_shape) = detect_slot_object_gap_move_shape(&move_code) else {
        return Ok(None);
    };
    if move_shape.object_array_field_index != object_array_field_index
        || move_shape.object_gap_start_field_index != object_gap_start_field_index
        || move_shape.object_gap_size_field_index != object_gap_size_field_index
    {
        return Ok(None);
    }
    if !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        slot_index_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        slot_limit_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        object_gap_start_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        object_gap_size_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        move_shape.object_anchor_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        move_shape.group_array_field_index,
        "[I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        move_shape.group_gap_start_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        move_shape.group_gap_size_field_index,
        "I",
    )? {
        return Ok(None);
    }
    let object_array_field = program.field_id(resolved.dex_file_index, object_array_field_index)?;
    if !object_array_field.type_descriptor.starts_with("[L") {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::SlotObjectGapEnsure {
        receiver_arg: 0,
        count_arg: 1,
        anchor_arg: 2,
        slot_index_field_index,
        slot_limit_field_index,
        object_array_field_index,
        object_gap_start_field_index,
        object_gap_size_field_index,
        object_anchor_field_index: move_shape.object_anchor_field_index,
        group_array_field_index: move_shape.group_array_field_index,
        group_gap_start_field_index: move_shape.group_gap_start_field_index,
        group_gap_size_field_index: move_shape.group_gap_size_field_index,
    }))
}

pub(in crate::dex_run) fn detect_slot_object_gap_ensure_shape(
    code: &DexCodeItem,
) -> Option<(u32, u32, u32, u32, u32, u32)> {
    let ins = &code.instructions;
    if code.registers_size != 12 || code.ins_size != 3 || code.outs_size != 5 || ins.len() != 72 {
        return None;
    }
    if ins[0] != 0x0a3d
        || ins[1] != 0x0047
        || ins[2] != 0x9052
        || ins[4] != 0x306e
        || ins[7] != 0x9b52
        || ins[9] != 0x9052
        || ins[11] != 0xa035
        || ins[13] != 0x9154
        || ins[15] != 0x1221
        || ins[20] != 0x0590
        || ins[28] != 0x2071
        || ins[48] != 0x5b71
        || ins[52] != 0x5271
        || ins[55] != 0x955b
        || ins[58] != 0x9152
        || ins[63] != 0x9159
        || ins[66] != 0x9b59
        || ins[69] != 0x9059
        || ins[71] != 0x000e
    {
        return None;
    }

    Some((
        u32::from(ins[3]),
        u32::from(ins[8]),
        u32::from(ins[10]),
        u32::from(ins[14]),
        u32::from(ins[59]),
        u32::from(ins[5]),
    ))
}

pub(in crate::dex_run) fn detect_slot_object_update_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_slot_object_update_shape(code) else {
        return Ok(None);
    };
    let slot_gap_method =
        program.method_id(resolved.dex_file_index, shape.slot_gap_method_index)?;
    if slot_gap_method.class_descriptor != resolved.method.class_descriptor
        || !slot_gap_method.proto.descriptor_is("(II)V")
    {
        return Ok(None);
    }
    let Some(MethodIntrinsic::SlotObjectGapEnsure {
        receiver_arg: 0,
        count_arg: 1,
        anchor_arg: 2,
        slot_index_field_index,
        slot_limit_field_index,
        object_array_field_index,
        object_gap_start_field_index,
        object_gap_size_field_index,
        object_anchor_field_index,
        group_array_field_index,
        group_gap_start_field_index,
        group_gap_size_field_index,
    }) = method_ref_intrinsic(
        program,
        resolved.dex_file_index,
        shape.slot_gap_method_index,
    )?
    else {
        return Ok(None);
    };
    if shape.slot_index_field_index != slot_index_field_index
        || shape.slot_limit_field_index != slot_limit_field_index
        || shape.object_array_field_index != object_array_field_index
    {
        return Ok(None);
    }

    let data_address_method =
        program.method_id(resolved.dex_file_index, shape.data_address_method_index)?;
    if data_address_method.class_descriptor != resolved.method.class_descriptor
        || !data_address_method.proto.descriptor_is("(I)I")
    {
        return Ok(None);
    }
    let Some(data_address_resolved) = program.resolve_exact_method(&data_address_method)? else {
        return Ok(None);
    };
    let data_address_code = program.code_item(&data_address_resolved)?;
    let Some((data_gap_size_field_index, data_gap_start_field_index)) =
        detect_slot_object_data_address_shape(&data_address_code)
    else {
        return Ok(None);
    };
    if data_gap_size_field_index != object_gap_size_field_index
        || data_gap_start_field_index != object_gap_start_field_index
    {
        return Ok(None);
    }
    if !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        shape.insert_count_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        shape.insert_anchor_field_index,
        "I",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::SlotObjectUpdate {
        receiver_arg: 0,
        value_arg: 1,
        insert_count_field_index: shape.insert_count_field_index,
        insert_anchor_field_index: shape.insert_anchor_field_index,
        slot_index_field_index,
        slot_limit_field_index,
        object_array_field_index,
        object_gap_start_field_index,
        object_gap_size_field_index,
        object_anchor_field_index,
        group_array_field_index,
        group_gap_start_field_index,
        group_gap_size_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct SlotObjectUpdateShape {
    pub(in crate::dex_run) insert_count_field_index: u32,
    pub(in crate::dex_run) insert_anchor_field_index: u32,
    pub(in crate::dex_run) object_array_field_index: u32,
    pub(in crate::dex_run) slot_index_field_index: u32,
    pub(in crate::dex_run) slot_limit_field_index: u32,
    pub(in crate::dex_run) slot_gap_method_index: u32,
    pub(in crate::dex_run) data_address_method_index: u32,
}

// cite: art dex_instruction_list.h#IGET, CONST_4, IF_LEZ, INVOKE_VIRTUAL, IGET_OBJECT, ADD_INT_LIT8, IPUT, MOVE_RESULT, AGET_OBJECT, IF_LE, GOTO, CONST_STRING, INVOKE_STATIC, SUB_INT_2ADDR, APUT_OBJECT, RETURN_OBJECT
pub(in crate::dex_run) fn detect_slot_object_update_shape(
    code: &DexCodeItem,
) -> Option<SlotObjectUpdateShape> {
    let ins = &code.instructions;
    if code.registers_size != 6 || code.ins_size != 2 || code.outs_size != 3 || ins.len() != 48 {
        return None;
    }
    let fixed = [
        (0, 0x4052),
        (2, 0x1112),
        (3, 0x003d),
        (4, 0x0007),
        (5, 0x4052),
        (7, 0x306e),
        (9, 0x0014),
        (10, 0x4054),
        (12, 0x4252),
        (14, 0x03d8),
        (15, 0x0102),
        (16, 0x4359),
        (18, 0x206e),
        (20, 0x0024),
        (21, 0x020a),
        (22, 0x0046),
        (23, 0x0200),
        (24, 0x4252),
        (26, 0x4352),
        (28, 0x3236),
        (29, 0x0003),
        (30, 0x0628),
        (33, 0x1071),
        (35, 0x0002),
        (36, 0x4254),
        (38, 0x4352),
        (40, 0x13b1),
        (41, 0x206e),
        (43, 0x0034),
        (44, 0x010a),
        (45, 0x054d),
        (46, 0x0102),
        (47, 0x0011),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[13] != ins[17] || ins[13] != ins[25] || ins[13] != ins[39] {
        return None;
    }
    if ins[11] != ins[37] {
        return None;
    }
    if ins[19] != ins[42] {
        return None;
    }

    Some(SlotObjectUpdateShape {
        insert_count_field_index: u32::from(ins[1]),
        insert_anchor_field_index: u32::from(ins[6]),
        object_array_field_index: u32::from(ins[11]),
        slot_index_field_index: u32::from(ins[13]),
        slot_limit_field_index: u32::from(ins[27]),
        slot_gap_method_index: u32::from(ins[8]),
        data_address_method_index: u32::from(ins[19]),
    })
}

// cite: androidx SlotTable.kt#dataIndexToDataAddress
pub(in crate::dex_run) fn detect_slot_object_data_address_shape(
    code: &DexCodeItem,
) -> Option<(u32, u32)> {
    let ins = &code.instructions;
    if code.registers_size != 4 || code.ins_size != 2 || code.outs_size != 0 || ins.len() != 12 {
        return None;
    }
    let fixed = [
        (0, 0x2052),
        (2, 0x2152),
        (4, 0x1335),
        (5, 0x0004),
        (6, 0x0112),
        (7, 0x0228),
        (8, 0x1112),
        (9, 0x10b2),
        (10, 0x30b0),
        (11, 0x000f),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }

    Some((u32::from(ins[1]), u32::from(ins[3])))
}

pub(in crate::dex_run) fn detect_slot_group_data_index_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_slot_group_data_index_shape(code) else {
        return Ok(None);
    };
    let capacity_method =
        program.method_id(resolved.dex_file_index, shape.capacity_method_index)?;
    if capacity_method.class_descriptor != resolved.method.class_descriptor
        || !capacity_method.proto.descriptor_is("()I")
    {
        return Ok(None);
    }
    let Some(capacity_resolved) = program.resolve_exact_method(&capacity_method)? else {
        return Ok(None);
    };
    let capacity_code = program.code_item(&capacity_resolved)?;
    let Some(group_array_field_index) = detect_slot_group_capacity_shape(&capacity_code) else {
        return Ok(None);
    };
    if !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        group_array_field_index,
        "[I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        shape.object_gap_size_field_index,
        "I",
    )? {
        return Ok(None);
    }
    let object_array_field =
        program.field_id(resolved.dex_file_index, shape.object_array_field_index)?;
    if !object_array_field.type_descriptor.starts_with("[L") {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::SlotGroupDataIndex {
        receiver_arg: 0,
        groups_arg: 1,
        address_arg: 2,
        group_array_field_index,
        object_array_field_index: shape.object_array_field_index,
        object_gap_size_field_index: shape.object_gap_size_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct SlotGroupDataIndexShape {
    pub(in crate::dex_run) capacity_method_index: u32,
    pub(in crate::dex_run) object_array_field_index: u32,
    pub(in crate::dex_run) object_gap_size_field_index: u32,
}

// cite: androidx SlotTable.kt#dataIndex, dataAnchorToDataIndex
pub(in crate::dex_run) fn detect_slot_group_data_index_shape(
    code: &DexCodeItem,
) -> Option<SlotGroupDataIndexShape> {
    let ins = &code.instructions;
    if code.registers_size != 4 || code.ins_size != 3 || code.outs_size != 1 || ins.len() != 32 {
        return None;
    }
    let fixed = [
        (0, 0x106e),
        (2, 0x0001),
        (3, 0x000a),
        (4, 0x0334),
        (5, 0x0009),
        (6, 0x1254),
        (8, 0x2221),
        (9, 0x1352),
        (11, 0x32b1),
        (12, 0x020f),
        (13, 0x03da),
        (14, 0x0503),
        (15, 0x03d8),
        (16, 0x0403),
        (17, 0x0244),
        (18, 0x0302),
        (19, 0x1352),
        (21, 0x1054),
        (23, 0x0021),
        (24, 0x023b),
        (25, 0x0007),
        (26, 0x30b1),
        (27, 0x20b0),
        (28, 0x00d8),
        (29, 0x0100),
        (30, 0x000f),
        (31, 0x020f),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[7] != ins[22] || ins[10] != ins[20] {
        return None;
    }

    Some(SlotGroupDataIndexShape {
        capacity_method_index: u32::from(ins[1]),
        object_array_field_index: u32::from(ins[7]),
        object_gap_size_field_index: u32::from(ins[10]),
    })
}

// cite: androidx SlotTable.kt#capacity
pub(in crate::dex_run) fn detect_slot_group_capacity_shape(code: &DexCodeItem) -> Option<u32> {
    let ins = &code.instructions;
    if code.registers_size != 2 || code.ins_size != 1 || code.outs_size != 0 || ins.len() != 6 {
        return None;
    }
    if ins[0] != 0x1054
        || ins[2] != 0x0021
        || ins[3] != 0x00db
        || ins[4] != 0x0500
        || ins[5] != 0x000f
    {
        return None;
    }

    Some(u32::from(ins[1]))
}

pub(in crate::dex_run) fn detect_slot_group_size_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some((capacity_method_index, group_gap_size_field_index)) =
        detect_slot_group_size_shape(code)
    else {
        return Ok(None);
    };
    let capacity_method = program.method_id(resolved.dex_file_index, capacity_method_index)?;
    if capacity_method.class_descriptor != resolved.method.class_descriptor
        || !capacity_method.proto.descriptor_is("()I")
    {
        return Ok(None);
    }
    let Some(capacity_resolved) = program.resolve_exact_method(&capacity_method)? else {
        return Ok(None);
    };
    let capacity_code = program.code_item(&capacity_resolved)?;
    let Some(group_array_field_index) = detect_slot_group_capacity_shape(&capacity_code) else {
        return Ok(None);
    };
    if !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        group_array_field_index,
        "[I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        group_gap_size_field_index,
        "I",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::SlotGroupSize {
        receiver_arg: 0,
        group_array_field_index,
        group_gap_size_field_index,
    }))
}

// cite: androidx SlotTable.kt#size, capacity
pub(in crate::dex_run) fn detect_slot_group_size_shape(code: &DexCodeItem) -> Option<(u32, u32)> {
    let ins = &code.instructions;
    if code.registers_size != 3 || code.ins_size != 1 || code.outs_size != 1 || ins.len() != 8 {
        return None;
    }
    if ins[0] != 0x106e
        || ins[2] != 0x0002
        || ins[3] != 0x000a
        || ins[4] != 0x2152
        || ins[6] != 0x10b1
        || ins[7] != 0x000f
    {
        return None;
    }

    Some((u32::from(ins[1]), u32::from(ins[5])))
}

pub(in crate::dex_run) fn detect_slot_group_address_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some((group_gap_size_field_index, group_gap_start_field_index)) =
        detect_slot_group_address_shape(code)
    else {
        return Ok(None);
    };
    if !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        group_gap_size_field_index,
        "I",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        group_gap_start_field_index,
        "I",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::SlotGroupAddress {
        receiver_arg: 0,
        index_arg: 1,
        group_gap_start_field_index,
        group_gap_size_field_index,
    }))
}

// cite: androidx SlotTable.kt#groupIndexToAddress
pub(in crate::dex_run) fn detect_slot_group_address_shape(
    code: &DexCodeItem,
) -> Option<(u32, u32)> {
    let ins = &code.instructions;
    if code.registers_size != 4 || code.ins_size != 2 || code.outs_size != 0 || ins.len() != 12 {
        return None;
    }
    let fixed = [
        (0, 0x2052),
        (2, 0x2152),
        (4, 0x1335),
        (5, 0x0004),
        (6, 0x0112),
        (7, 0x0228),
        (8, 0x1112),
        (9, 0x10b2),
        (10, 0x30b0),
        (11, 0x000f),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }

    Some((u32::from(ins[1]), u32::from(ins[3])))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct SlotObjectGapMoveShape {
    pub(in crate::dex_run) object_array_field_index: u32,
    pub(in crate::dex_run) object_gap_start_field_index: u32,
    pub(in crate::dex_run) object_gap_size_field_index: u32,
    pub(in crate::dex_run) object_anchor_field_index: u32,
    pub(in crate::dex_run) group_array_field_index: u32,
    pub(in crate::dex_run) group_gap_start_field_index: u32,
    pub(in crate::dex_run) group_gap_size_field_index: u32,
}

pub(in crate::dex_run) fn detect_slot_object_gap_move_shape(
    code: &DexCodeItem,
) -> Option<SlotObjectGapMoveShape> {
    let ins = &code.instructions;
    if code.registers_size != 12 || code.ins_size != 3 || code.outs_size != 5 || ins.len() != 145 {
        return None;
    }
    if ins[0] != 0x9052
        || ins[2] != 0x9152
        || ins[4] != 0x9252
        || ins[8] != 0x9354
        || ins[15] != 0x5171
        || ins[24] != 0x5571
        || ins[29] != 0x106e
        || ins[33] != 0x2071
        || ins[39] != 0x9354
        || ins[46] != 0x206e
        || ins[50] != 0x206e
        || ins[54] != 0x9552
        || ins[58] != 0x9654
        || ins[75] != 0x1071
        || ins[78] != 0x9854
        || ins[90] != 0x9652
        || ins[94] != 0x206e
        || ins[98] != 0x206e
        || ins[104] != 0x9554
        || ins[121] != 0x1071
        || ins[124] != 0x9754
        || ins[132] != 0x9552
        || ins[136] != 0x9552
        || ins[140] != 0x9b59
        || ins[142] != 0x9a59
        || ins[144] != 0x000e
    {
        return None;
    }

    Some(SlotObjectGapMoveShape {
        object_gap_size_field_index: u32::from(ins[1]),
        object_gap_start_field_index: u32::from(ins[3]),
        object_anchor_field_index: u32::from(ins[5]),
        object_array_field_index: u32::from(ins[9]),
        group_gap_start_field_index: u32::from(ins[55]),
        group_array_field_index: u32::from(ins[59]),
        group_gap_size_field_index: u32::from(ins[91]),
    })
}

pub(in crate::dex_run) fn grown_object_array_capacity(
    current: usize,
    needed: usize,
) -> Option<usize> {
    const MAX_ARRAY_SIZE: usize = 2_147_483_639;
    if needed > MAX_ARRAY_SIZE {
        return None;
    }
    let mut capacity = current.checked_add(current >> 1)?;
    if capacity < needed {
        capacity = needed;
    }
    if capacity > MAX_ARRAY_SIZE {
        capacity = MAX_ARRAY_SIZE;
    }
    Some(capacity)
}

pub(in crate::dex_run) fn detect_float_pack_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 21 {
        return Ok(None);
    }

    let Some(high_register) = invoke_static_one_arg(
        program,
        dex_file_index,
        ins,
        0,
        "Ljava/lang/Float;",
        "floatToRawIntBits",
        "(F)I",
    )?
    else {
        return Ok(None);
    };
    let Some(high_arg) = parameter_word_index(code, high_register) else {
        return Ok(None);
    };
    let high_bits = dex_high_byte(ins[3]);
    let Some((packed_high, high_source)) = dex_12x(ins[4], 0x81) else {
        return Ok(None);
    };
    if dex_opcode(ins[3]) != 0x0a || high_source != high_bits {
        return Ok(None);
    }

    let Some(low_register) = invoke_static_one_arg(
        program,
        dex_file_index,
        ins,
        5,
        "Ljava/lang/Float;",
        "floatToRawIntBits",
        "(F)I",
    )?
    else {
        return Ok(None);
    };
    let Some(low_arg) = parameter_word_index(code, low_register) else {
        return Ok(None);
    };
    let low_bits = dex_high_byte(ins[8]);
    let Some((packed_low, low_source)) = dex_12x(ins[9], 0x81) else {
        return Ok(None);
    };
    if dex_opcode(ins[8]) != 0x0a || low_source != low_bits {
        return Ok(None);
    }

    if dex_opcode(ins[10]) != 0x13 || ins[11] as i16 != 32 {
        return Ok(None);
    }
    let shift_register = dex_high_byte(ins[10]);
    if dex_12x(ins[12], 0xc3) != Some((packed_high, shift_register)) {
        return Ok(None);
    }
    if dex_opcode(ins[13]) != 0x18
        || ins[14] != 0xffff
        || ins[15] != 0xffff
        || ins[16] != 0
        || ins[17] != 0
    {
        return Ok(None);
    }
    let mask_register = dex_high_byte(ins[13]);
    if dex_12x(ins[18], 0xc0) != Some((packed_low, mask_register)) {
        return Ok(None);
    }
    if dex_12x(ins[19], 0xc1) != Some((packed_low, packed_high)) {
        return Ok(None);
    }
    if dex_opcode(ins[20]) != 0x10 || dex_high_byte(ins[20]) != packed_low {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::FloatPack { high_arg, low_arg }))
}

pub(in crate::dex_run) fn detect_affine_float_pack_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 15 {
        return Ok(None);
    }

    let Some((x_offset_register, receiver_register)) = dex_12x(ins[0], 0x52) else {
        return Ok(None);
    };
    let x_offset_field_index = u32::from(ins[1]);
    let Some((x_register, x_offset_source)) = dex_12x(ins[2], 0xc6) else {
        return Ok(None);
    };
    if x_offset_source != x_offset_register {
        return Ok(None);
    }

    let Some((scale_register, scale_receiver_register)) = dex_12x(ins[3], 0x52) else {
        return Ok(None);
    };
    if scale_receiver_register != receiver_register {
        return Ok(None);
    }
    let scale_field_index = u32::from(ins[4]);
    if dex_12x(ins[5], 0xc9) != Some((x_register, scale_register)) {
        return Ok(None);
    }

    let Some((y_offset_register, y_receiver_register)) = dex_12x(ins[6], 0x52) else {
        return Ok(None);
    };
    if y_receiver_register != receiver_register {
        return Ok(None);
    }
    let y_offset_field_index = u32::from(ins[7]);
    let Some((y_register, y_offset_source)) = dex_12x(ins[8], 0xc6) else {
        return Ok(None);
    };
    if y_offset_source != y_offset_register {
        return Ok(None);
    }
    if dex_12x(ins[9], 0xc9) != Some((y_register, scale_register)) {
        return Ok(None);
    }

    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 10, 0x71, "(FF)J")?
        != Some(vec![x_register, y_register])
    {
        return Ok(None);
    }
    if !matches!(
        method_ref_intrinsic(program, dex_file_index, u32::from(ins[11]))?,
        Some(MethodIntrinsic::FloatPack {
            high_arg: 0,
            low_arg: 1
        })
    ) {
        return Ok(None);
    }

    if dex_opcode(ins[13]) != 0x0b {
        return Ok(None);
    }
    let result_register = dex_high_byte(ins[13]);
    if dex_opcode(ins[14]) != 0x10 || dex_high_byte(ins[14]) != result_register {
        return Ok(None);
    }

    let Some(receiver_arg) = parameter_word_index(code, receiver_register) else {
        return Ok(None);
    };
    let Some(x_arg) = parameter_word_index(code, x_register) else {
        return Ok(None);
    };
    let Some(y_arg) = parameter_word_index(code, y_register) else {
        return Ok(None);
    };

    if !field_ref_type_matches(program, dex_file_index, x_offset_field_index, "F")?
        || !field_ref_type_matches(program, dex_file_index, scale_field_index, "F")?
        || !field_ref_type_matches(program, dex_file_index, y_offset_field_index, "F")?
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::AffineFloatPack {
        receiver_arg,
        x_arg,
        y_arg,
        x_offset_field_index,
        scale_field_index,
        y_offset_field_index,
    }))
}

pub(in crate::dex_run) fn detect_matrix_point_transform_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_matrix_point_transform_shape(code) else {
        return Ok(None);
    };
    let ins = &code.instructions;
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 2, 0x71, "(FF)J")?
        != Some(vec![2, 3])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 6, 0x71, "(J[F)J")?
        != Some(vec![2, 3, shape.matrix_register])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 10, 0x71, "(J)F")?
        != Some(vec![2, 3])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 14, 0x71, "(J)F")?
        != Some(vec![2, 3])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 18, 0x71, "(FF)J")?
        != Some(vec![0, 2])
    {
        return Ok(None);
    }
    if !field_ref_type_matches(program, dex_file_index, shape.matrix_field_index, "[F")? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::MatrixPointTransform {
        receiver_arg: shape.receiver_arg,
        x_arg: shape.x_arg,
        y_arg: shape.y_arg,
        matrix_field_index: shape.matrix_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct MatrixPointTransformShape {
    pub(in crate::dex_run) receiver_arg: usize,
    pub(in crate::dex_run) x_arg: usize,
    pub(in crate::dex_run) y_arg: usize,
    pub(in crate::dex_run) matrix_register: u16,
    pub(in crate::dex_run) matrix_field_index: u32,
}

// cite: androidx Matrix.kt#map
pub(in crate::dex_run) fn detect_matrix_point_transform_shape(
    code: &DexCodeItem,
) -> Option<MatrixPointTransformShape> {
    let ins = &code.instructions;
    if code.registers_size != 4 || code.ins_size != 3 || code.outs_size != 3 || ins.len() != 23 {
        return None;
    }
    let fixed = [
        (0, 0x1054),
        (2, 0x2071),
        (4, 0x0032),
        (5, 0x020b),
        (6, 0x3071),
        (8, 0x0032),
        (9, 0x020b),
        (10, 0x2071),
        (12, 0x0032),
        (13, 0x000a),
        (14, 0x2071),
        (16, 0x0032),
        (17, 0x020a),
        (18, 0x2071),
        (20, 0x0020),
        (21, 0x020b),
        (22, 0x0210),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    let Some((matrix_register, receiver_register)) = dex_12x(ins[0], 0x54) else {
        return None;
    };
    let receiver_arg = parameter_word_index(code, receiver_register)?;
    let x_arg = parameter_word_index(code, 2)?;
    let y_arg = parameter_word_index(code, 3)?;

    Some(MatrixPointTransformShape {
        receiver_arg,
        x_arg,
        y_arg,
        matrix_register,
        matrix_field_index: u32::from(ins[1]),
    })
}

pub(in crate::dex_run) fn detect_long_high_float_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 9 {
        return Ok(None);
    }
    if dex_opcode(ins[0]) != 0x13 || ins[1] as i16 != 32 {
        return Ok(None);
    }
    let shift_register = dex_high_byte(ins[0]);
    let Some((value_register, shift_source)) = dex_12x(ins[2], 0xc4) else {
        return Ok(None);
    };
    if shift_source != shift_register {
        return Ok(None);
    }
    let Some(value_arg) = parameter_word_index(code, value_register) else {
        return Ok(None);
    };
    if dex_12x(ins[3], 0x84) != Some((value_register, value_register)) {
        return Ok(None);
    }
    let Some(bits_register) = invoke_static_one_arg(
        program,
        dex_file_index,
        ins,
        4,
        "Ljava/lang/Float;",
        "intBitsToFloat",
        "(I)F",
    )?
    else {
        return Ok(None);
    };
    if bits_register != value_register {
        return Ok(None);
    }
    if dex_opcode(ins[7]) != 0x0a || dex_high_byte(ins[7]) != value_register {
        return Ok(None);
    }
    if dex_opcode(ins[8]) != 0x0f || dex_high_byte(ins[8]) != value_register {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::LongHighFloat { value_arg }))
}

pub(in crate::dex_run) fn detect_long_low_float_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 12 {
        return Ok(None);
    }
    if dex_opcode(ins[0]) != 0x18
        || ins[1] != 0xffff
        || ins[2] != 0xffff
        || ins[3] != 0
        || ins[4] != 0
    {
        return Ok(None);
    }
    let mask_register = dex_high_byte(ins[0]);
    let Some((value_register, mask_source)) = dex_12x(ins[5], 0xc0) else {
        return Ok(None);
    };
    if mask_source != mask_register {
        return Ok(None);
    }
    let Some(value_arg) = parameter_word_index(code, value_register) else {
        return Ok(None);
    };
    if dex_12x(ins[6], 0x84) != Some((value_register, value_register)) {
        return Ok(None);
    }
    let Some(bits_register) = invoke_static_one_arg(
        program,
        dex_file_index,
        ins,
        7,
        "Ljava/lang/Float;",
        "intBitsToFloat",
        "(I)F",
    )?
    else {
        return Ok(None);
    };
    if bits_register != value_register {
        return Ok(None);
    }
    if dex_opcode(ins[10]) != 0x0a || dex_high_byte(ins[10]) != value_register {
        return Ok(None);
    }
    if dex_opcode(ins[11]) != 0x0f || dex_high_byte(ins[11]) != value_register {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::LongLowFloat { value_arg }))
}

pub(in crate::dex_run) fn detect_instance_field_getter_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
    return_type: &str,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 3 || code.ins_size != 1 {
        return Ok(None);
    }
    let Some(first_parameter) = code.registers_size.checked_sub(code.ins_size) else {
        return Ok(None);
    };

    let (iget_opcode, return_opcode, value_type) = match return_type {
        "Z" | "B" | "C" | "S" | "I" => (0x52, 0x0f, IntrinsicFieldValueType::Int),
        "J" => (0x53, 0x10, IntrinsicFieldValueType::Long),
        "F" => (0x52, 0x0f, IntrinsicFieldValueType::Float),
        _ if return_type.starts_with('L') || return_type.starts_with('[') => {
            (0x54, 0x11, IntrinsicFieldValueType::Object)
        }
        _ => return Ok(None),
    };
    let Some((value_register, receiver_register)) = dex_12x(ins[0], iget_opcode) else {
        return Ok(None);
    };
    if receiver_register != first_parameter {
        return Ok(None);
    }
    let field_index = u32::from(ins[1]);
    if dex_opcode(ins[2]) != return_opcode || dex_high_byte(ins[2]) != value_register {
        return Ok(None);
    }
    if !field_ref_type_matches(program, dex_file_index, field_index, return_type)? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::InstanceFieldGetter {
        receiver_arg: 0,
        field_index,
        value_type,
    }))
}

pub(in crate::dex_run) fn detect_float_array_getter_intrinsic(
    code: &DexCodeItem,
) -> Option<MethodIntrinsic> {
    let ins = &code.instructions;
    if ins.len() != 6 {
        return None;
    }
    let (array_register, object_register) = dex_12x(ins[0], 0x54)?;
    let receiver_arg = parameter_word_index(code, object_register)?;
    let field_index = u32::from(ins[1]);
    if dex_opcode(ins[2]) != 0x12 {
        return None;
    }
    let index_register = dex_nibble_a(ins[2]);
    let element_index = sign_extend_dex_nibble(dex_nibble_b(ins[2]));
    if dex_opcode(ins[3]) != 0x44 || dex_high_byte(ins[3]) != array_register {
        return None;
    }
    let array_and_index = ins[4];
    if (array_and_index & 0x00ff) != array_register
        || ((array_and_index >> 8) & 0x00ff) != index_register
    {
        return None;
    }
    if dex_opcode(ins[5]) != 0x0f || dex_high_byte(ins[5]) != array_register {
        return None;
    }

    Some(MethodIntrinsic::FloatArrayGetter {
        receiver_arg,
        field_index,
        element_index,
    })
}

pub(in crate::dex_run) fn detect_circular_float_interpolation_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 172 || code.ins_size != 3 {
        return Ok(None);
    }
    let Some(first_parameter) = code.registers_size.checked_sub(code.ins_size) else {
        return Ok(None);
    };
    let x_register = first_parameter;
    let y_register = first_parameter + 1;
    let progress_register = first_parameter + 2;

    let Some((_size_register, size_receiver)) = dex_12x(ins[22], 0x52) else {
        return Ok(None);
    };
    if size_receiver != x_register {
        return Ok(None);
    }
    let size_field_index = u32::from(ins[23]);
    for pc in [51usize, 80] {
        let Some((_, receiver)) = dex_12x(ins[pc], 0x52) else {
            return Ok(None);
        };
        if receiver != x_register || u32::from(ins[pc + 1]) != size_field_index {
            return Ok(None);
        }
    }

    let Some((array_field_index, getter_size_field_index)) =
        method_ref_checked_float_vector_getter_fields(program, dex_file_index, u32::from(ins[46]))?
    else {
        return Ok(None);
    };
    if getter_size_field_index != size_field_index {
        return Ok(None);
    }
    for pc in [45usize, 55, 83, 87, 96, 100, 119, 129] {
        let Some((array_field, size_field)) = method_ref_checked_float_vector_getter_fields(
            program,
            dex_file_index,
            u32::from(ins[pc + 1]),
        )?
        else {
            return Ok(None);
        };
        if array_field != array_field_index || size_field != size_field_index {
            return Ok(None);
        }
    }

    for pc in [92usize, 105, 124, 135] {
        if !matches!(
            method_ref_intrinsic(program, dex_file_index, u32::from(ins[pc + 1]))?,
            Some(MethodIntrinsic::FloatRemAddRem { .. })
        ) {
            return Ok(None);
        }
    }

    if dex_opcode(ins[10]) != 0x12 || dex_high_byte(ins[10]) != 0 {
        return Ok(None);
    }
    if dex_opcode(ins[15]) != 0x15 || f32::from_bits(u32::from(ins[16]) << 16) != 1.0 {
        return Ok(None);
    }
    if !field_ref_type_matches(program, dex_file_index, size_field_index, "I")?
        || !field_ref_type_matches(program, dex_file_index, array_field_index, "[F")?
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::CircularFloatInterpolation {
        x_arg: parameter_word_index(code, x_register).unwrap_or(0),
        y_arg: parameter_word_index(code, y_register).unwrap_or(1),
        progress_arg: parameter_word_index(code, progress_register).unwrap_or(2),
        array_field_index,
        size_field_index,
    }))
}

pub(in crate::dex_run) fn method_ref_checked_float_vector_getter_fields(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
) -> Result<Option<(u32, u32)>> {
    let method = program.method_id(dex_file_index, method_index)?;
    if !method.proto.descriptor_is("(I)F") {
        return Ok(None);
    }
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    let ins = &code.instructions;
    if ins.len() != 18 || code.ins_size != 2 {
        return Ok(None);
    }
    let Some(first_parameter) = code.registers_size.checked_sub(code.ins_size) else {
        return Ok(None);
    };
    let receiver_register = first_parameter;
    let index_register = first_parameter + 1;
    let Some((_size_register, size_receiver)) = dex_12x(ins[2], 0x52) else {
        return Ok(None);
    };
    if size_receiver != receiver_register {
        return Ok(None);
    }
    let size_field_index = u32::from(ins[3]);
    let Some((array_register, array_receiver)) = dex_12x(ins[6], 0x54) else {
        return Ok(None);
    };
    if array_receiver != receiver_register {
        return Ok(None);
    }
    let array_field_index = u32::from(ins[7]);
    let Some((value_register, array_source, index_source)) = dex_23x(ins[8], ins[9], 0x44) else {
        return Ok(None);
    };
    if array_source != array_register || index_source != index_register {
        return Ok(None);
    }
    if dex_opcode(ins[10]) != 0x0f || dex_high_byte(ins[10]) != value_register {
        return Ok(None);
    }
    if !field_ref_type_matches(program, dex_file_index, size_field_index, "I")?
        || !field_ref_type_matches(program, dex_file_index, array_field_index, "[F")?
    {
        return Ok(None);
    }

    Ok(Some((array_field_index, size_field_index)))
}

pub(in crate::dex_run) fn detect_float_array_pair_transform_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 37 {
        return Ok(None);
    }

    let Some((array_register, receiver_register)) = dex_12x(ins[0], 0x54) else {
        return Ok(None);
    };
    let array_field_index = u32::from(ins[1]);
    let Some((x_register, array_source, index_register)) = dex_23x(ins[2], ins[3], 0x44) else {
        return Ok(None);
    };
    if array_source != array_register {
        return Ok(None);
    }
    let Some((next_index_register, index_source, offset)) = dex_22b(ins[4], ins[5], 0xd8) else {
        return Ok(None);
    };
    if index_source != index_register || offset != 1 {
        return Ok(None);
    }
    let Some((y_register, second_array_source, second_index_source)) =
        dex_23x(ins[6], ins[7], 0x44)
    else {
        return Ok(None);
    };
    if second_array_source != array_register || second_index_source != next_index_register {
        return Ok(None);
    }

    let invoke_opcode = dex_opcode(ins[8]);
    let transform_is_interface = match invoke_opcode {
        0x6e => false,
        0x72 => true,
        _ => return Ok(None),
    };
    let Some(invoke_args) =
        invoke_35c_args_matching_proto(program, dex_file_index, ins, 8, invoke_opcode, "(FF)J")?
    else {
        return Ok(None);
    };
    if invoke_args.len() != 3 || invoke_args[1] != x_register || invoke_args[2] != y_register {
        return Ok(None);
    }
    let transformer_register = invoke_args[0];
    let transform_method_index = u32::from(ins[9]);

    if dex_opcode(ins[11]) != 0x0b {
        return Ok(None);
    }
    let packed_register = dex_high_byte(ins[11]);
    if dex_opcode(ins[12]) != 0x13 || ins[13] as i16 != 32 {
        return Ok(None);
    }
    let shift_register = dex_high_byte(ins[12]);
    let Some((high_long_register, packed_source, shift_source)) = dex_23x(ins[14], ins[15], 0xa4)
    else {
        return Ok(None);
    };
    if packed_source != packed_register || shift_source != shift_register {
        return Ok(None);
    }
    let Some((high_int_register, high_long_source)) = dex_12x(ins[16], 0x84) else {
        return Ok(None);
    };
    if high_long_source != high_long_register {
        return Ok(None);
    }
    if invoke_static_one_arg(
        program,
        dex_file_index,
        ins,
        17,
        "Ljava/lang/Float;",
        "intBitsToFloat",
        "(I)F",
    )? != Some(high_int_register)
    {
        return Ok(None);
    }
    if dex_opcode(ins[20]) != 0x0a || dex_high_byte(ins[20]) != high_int_register {
        return Ok(None);
    }
    if dex_23x(ins[21], ins[22], 0x4b) != Some((high_int_register, array_register, index_register))
    {
        return Ok(None);
    }

    if dex_opcode(ins[23]) != 0x18
        || ins[24] != 0xffff
        || ins[25] != 0xffff
        || ins[26] != 0
        || ins[27] != 0
    {
        return Ok(None);
    }
    let mask_register = dex_high_byte(ins[23]);
    if dex_12x(ins[28], 0xc0) != Some((mask_register, packed_register)) {
        return Ok(None);
    }
    let Some((low_int_register, low_long_source)) = dex_12x(ins[29], 0x84) else {
        return Ok(None);
    };
    if low_long_source != mask_register {
        return Ok(None);
    }
    if invoke_static_one_arg(
        program,
        dex_file_index,
        ins,
        30,
        "Ljava/lang/Float;",
        "intBitsToFloat",
        "(I)F",
    )? != Some(low_int_register)
    {
        return Ok(None);
    }
    if dex_opcode(ins[33]) != 0x0a || dex_high_byte(ins[33]) != low_int_register {
        return Ok(None);
    }
    if dex_23x(ins[34], ins[35], 0x4b)
        != Some((low_int_register, array_register, next_index_register))
    {
        return Ok(None);
    }
    if ins[36] != 0x000e {
        return Ok(None);
    }

    let Some(receiver_arg) = parameter_word_index(code, receiver_register) else {
        return Ok(None);
    };
    let Some(transformer_arg) = parameter_word_index(code, transformer_register) else {
        return Ok(None);
    };
    let Some(index_arg) = parameter_word_index(code, index_register) else {
        return Ok(None);
    };
    if !field_ref_type_matches(program, dex_file_index, array_field_index, "[F")? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::FloatArrayPairTransform {
        receiver_arg,
        transformer_arg,
        index_arg,
        array_field_index,
        transform_method_index,
        transform_is_interface,
    }))
}

pub(in crate::dex_run) fn detect_float_rem_add_rem_intrinsic(
    code: &DexCodeItem,
) -> Option<MethodIntrinsic> {
    let ins = &code.instructions;
    if ins.len() != 4 {
        return None;
    }
    let (left_register, right_register) = dex_12x(ins[0], 0xca)?;
    if dex_12x(ins[1], 0xc6) != Some((left_register, right_register)) {
        return None;
    }
    if dex_12x(ins[2], 0xca) != Some((left_register, right_register)) {
        return None;
    }
    if dex_opcode(ins[3]) != 0x0f || dex_high_byte(ins[3]) != left_register {
        return None;
    }

    Some(MethodIntrinsic::FloatRemAddRem {
        left_arg: parameter_word_index(code, left_register)?,
        right_arg: parameter_word_index(code, right_register)?,
    })
}

pub(in crate::dex_run) fn detect_float_lerp_intrinsic(
    code: &DexCodeItem,
) -> Option<MethodIntrinsic> {
    let ins = &code.instructions;
    if ins.len() != 7 {
        return None;
    }
    if dex_opcode(ins[0]) != 0x12 || dex_nibble_b(ins[0]) != 1 {
        return None;
    }
    let temp_register = dex_nibble_a(ins[0]);
    if dex_12x(ins[1], 0x82) != Some((temp_register, temp_register)) {
        return None;
    }
    let Some((temp_sub_register, fraction_register)) = dex_12x(ins[2], 0xc7) else {
        return None;
    };
    if temp_sub_register != temp_register {
        return None;
    }
    let Some((temp_mul_register, start_register)) = dex_12x(ins[3], 0xc8) else {
        return None;
    };
    if temp_mul_register != temp_register {
        return None;
    }
    let Some((fraction_mul_register, end_register)) = dex_12x(ins[4], 0xc8) else {
        return None;
    };
    if fraction_mul_register != fraction_register {
        return None;
    }
    if dex_12x(ins[5], 0xc6) != Some((fraction_register, temp_register)) {
        return None;
    }
    if dex_opcode(ins[6]) != 0x0f || dex_high_byte(ins[6]) != fraction_register {
        return None;
    }

    Some(MethodIntrinsic::FloatLerp {
        start_arg: parameter_word_index(code, start_register)?,
        end_arg: parameter_word_index(code, end_register)?,
        fraction_arg: parameter_word_index(code, fraction_register)?,
    })
}

pub(in crate::dex_run) fn detect_float_atan2_normalize_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 12 {
        return Ok(None);
    }
    let Some((wide_y, y_register)) = dex_12x(ins[0], 0x89) else {
        return Ok(None);
    };
    let Some((wide_x, x_register)) = dex_12x(ins[1], 0x89) else {
        return Ok(None);
    };
    let Some(y_arg) = parameter_word_index(code, y_register) else {
        return Ok(None);
    };
    let Some(x_arg) = parameter_word_index(code, x_register) else {
        return Ok(None);
    };
    let Some(args) = invoke_static_args(
        program,
        dex_file_index,
        ins,
        2,
        "Ljava/lang/Math;",
        "atan2",
        "(DD)D",
    )?
    else {
        return Ok(None);
    };
    if args != [wide_y, wide_y + 1, wide_x, wide_x + 1] {
        return Ok(None);
    }
    if dex_opcode(ins[5]) != 0x0b {
        return Ok(None);
    }
    let result_wide = dex_high_byte(ins[5]);
    if dex_12x(ins[6], 0x8c) != Some((result_wide, result_wide)) {
        return Ok(None);
    }
    if dex_opcode(ins[7]) != 0x60 {
        return Ok(None);
    }
    let limit_register = dex_high_byte(ins[7]);
    let limit_field_index = u32::from(ins[8]);
    if dex_12x(ins[9], 0xc6) != Some((result_wide, limit_register)) {
        return Ok(None);
    }
    if dex_12x(ins[10], 0xca) != Some((result_wide, limit_register)) {
        return Ok(None);
    }
    if dex_opcode(ins[11]) != 0x0f || dex_high_byte(ins[11]) != result_wide {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::FloatAtan2Normalize {
        x_arg,
        y_arg,
        limit_field_index,
    }))
}

pub(in crate::dex_run) fn detect_cubic_float_array_pack_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 62 {
        return Ok(None);
    }
    let fixed = [
        (0, 0x1012),
        (1, 0x0182),
        (2, 0xa1c7),
        (3, 0x0212),
        (4, 0x9354),
        (6, 0x0244),
        (7, 0x0203),
        (8, 0x04a8),
        (9, 0x0101),
        (10, 0x14c8),
        (11, 0x42c8),
        (12, 0x2512),
        (13, 0x0544),
        (14, 0x0503),
        (15, 0x3612),
        (16, 0x6782),
        (17, 0xa7c8),
        (18, 0x08a8),
        (19, 0x0107),
        (20, 0x18c8),
        (21, 0x85c8),
        (22, 0x25c6),
        (23, 0x4212),
        (24, 0x0244),
        (25, 0x0203),
        (26, 0xa7c8),
        (27, 0x17c8),
        (28, 0x72c8),
        (29, 0x52c6),
        (30, 0x106e),
        (32, 0x0009),
        (33, 0x010a),
        (34, 0x05a8),
        (35, 0x0a0a),
        (36, 0xa5c8),
        (37, 0x51c8),
        (38, 0x21c6),
        (39, 0x0a44),
        (40, 0x0003),
        (41, 0x4ac8),
        (42, 0x0044),
        (43, 0x0603),
        (44, 0x80c8),
        (45, 0xa0c6),
        (46, 0x5a12),
        (47, 0x0a44),
        (48, 0x0a03),
        (49, 0x7ac8),
        (50, 0x0ac6),
        (51, 0x106e),
        (53, 0x0009),
        (54, 0x000a),
        (55, 0x50c8),
        (56, 0xa0c6),
        (57, 0x2071),
        (59, 0x0001),
        (60, 0x000b),
        (61, 0x0010),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return Ok(None);
        }
    }
    let Some((_, receiver_register)) = dex_12x(ins[4], 0x54) else {
        return Ok(None);
    };
    let Some((_, t_register)) = dex_12x(ins[2], 0xc7) else {
        return Ok(None);
    };
    let Some(receiver_arg) = parameter_word_index(code, receiver_register) else {
        return Ok(None);
    };
    let Some(t_arg) = parameter_word_index(code, t_register) else {
        return Ok(None);
    };
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 30, 0x6e, "()F")?
        != Some(vec![receiver_register])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 51, 0x6e, "()F")?
        != Some(vec![receiver_register])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 57, 0x71, "(FF)J")?
        != Some(vec![1, 0])
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::CubicFloatArrayPack {
        receiver_arg,
        t_arg,
        field_index: u32::from(ins[5]),
    }))
}

pub(in crate::dex_run) fn detect_path_angle_delta_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let ins = &code.instructions;
    if ins.len() != 53 {
        return Ok(None);
    }
    let fixed = [
        (0, 0x001a),
        (2, 0x4154),
        (4, 0x2071),
        (6, 0x0001),
        (7, 0x001a),
        (9, 0x4254),
        (11, 0x2071),
        (13, 0x0002),
        (14, 0x206e),
        (16, 0x0051),
        (17, 0x000b),
        (18, 0x2071),
        (20, 0x0010),
        (21, 0x050a),
        (22, 0x2352),
        (24, 0x35c7),
        (25, 0x2071),
        (27, 0x0010),
        (28, 0x000a),
        (29, 0x2152),
        (31, 0x10c7),
        (32, 0x2071),
        (34, 0x0005),
        (35, 0x050a),
        (36, 0x4052),
        (38, 0x05c7),
        (39, 0x0060),
        (41, 0x2071),
        (43, 0x0005),
        (44, 0x050a),
        (45, 0x4052),
        (47, 0x05c7),
        (48, 0x1071),
        (50, 0x0005),
        (51, 0x050a),
        (52, 0x050f),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return Ok(None);
        }
    }
    let Some((curve_register, receiver_register)) = dex_12x(ins[2], 0x54) else {
        return Ok(None);
    };
    let Some((anchor_register, receiver_register_2)) = dex_12x(ins[9], 0x54) else {
        return Ok(None);
    };
    if receiver_register != receiver_register_2 {
        return Ok(None);
    }
    let t_register = (ins[16] >> 4) & 0x000f;
    let Some(receiver_arg) = parameter_word_index(code, receiver_register) else {
        return Ok(None);
    };
    let Some(t_arg) = parameter_word_index(code, t_register) else {
        return Ok(None);
    };
    if invoke_35c_args_matching_proto(
        program,
        dex_file_index,
        ins,
        4,
        0x71,
        "(Ljava/lang/Object;Ljava/lang/String;)V",
    )? != Some(vec![curve_register, 0])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(
        program,
        dex_file_index,
        ins,
        11,
        0x71,
        "(Ljava/lang/Object;Ljava/lang/String;)V",
    )? != Some(vec![anchor_register, 0])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 14, 0x6e, "(F)J")?
        != Some(vec![curve_register, t_register])
    {
        return Ok(None);
    }
    let curve_array_field_index =
        match method_ref_intrinsic(program, dex_file_index, u32::from(ins[15]))? {
            Some(MethodIntrinsic::CubicFloatArrayPack { field_index, .. }) => field_index,
            _ => return Ok(None),
        };
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 18, 0x71, "(J)F")?
        != Some(vec![0, 1])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 25, 0x71, "(J)F")?
        != Some(vec![0, 1])
    {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 32, 0x71, "(FF)F")?
        != Some(vec![5, 0])
    {
        return Ok(None);
    }
    if !matches!(
        method_ref_intrinsic(program, dex_file_index, u32::from(ins[33]))?,
        Some(MethodIntrinsic::FloatAtan2Normalize { .. })
    ) {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 41, 0x71, "(FF)F")?
        != Some(vec![5, 0])
    {
        return Ok(None);
    }
    if !matches!(
        method_ref_intrinsic(program, dex_file_index, u32::from(ins[42]))?,
        Some(MethodIntrinsic::FloatRemAddRem { .. })
    ) {
        return Ok(None);
    }
    if invoke_35c_args_matching_proto(program, dex_file_index, ins, 48, 0x71, "(F)F")?
        != Some(vec![5])
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        dex_file_index,
        u32::from(ins[49]),
        "Ljava/lang/Math;",
        "abs",
        "(F)F",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::PathAngleDelta {
        receiver_arg,
        t_arg,
        curve_field_index: u32::from(ins[3]),
        curve_array_field_index,
        anchor_field_index: u32::from(ins[10]),
        anchor_x_field_index: u32::from(ins[23]),
        anchor_y_field_index: u32::from(ins[30]),
        start_angle_field_index: u32::from(ins[37]),
        offset_field_index: u32::from(ins[46]),
        limit_field_index: u32::from(ins[40]),
    }))
}

pub(in crate::dex_run) fn detect_cubic_transform_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_cubic_transform_shape(code) else {
        return Ok(None);
    };
    let mutable_cubic_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.mutable_cubic_type_index)?;
    if mutable_cubic_descriptor != resolved.method.proto.return_type {
        return Ok(None);
    }
    let float_array_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.float_array_type_index)?;
    if float_array_descriptor != "[F" {
        return Ok(None);
    }
    let points_field = program.field_id(resolved.dex_file_index, shape.points_field_index)?;
    if points_field.type_descriptor != "[F" {
        return Ok(None);
    }
    let constructor = program.method_id(resolved.dex_file_index, shape.constructor_method_index)?;
    if constructor.class_descriptor != points_field.class_descriptor
        || constructor.name != "<init>"
        || !constructor.proto.descriptor_is("([F)V")
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.arraycopy_method_index,
        "Ljava/lang/System;",
        "arraycopy",
        "(Ljava/lang/Object;ILjava/lang/Object;II)V",
    )? {
        return Ok(None);
    }
    let transform_point =
        program.method_id(resolved.dex_file_index, shape.transform_point_method_index)?;
    if transform_point.class_descriptor != resolved.method.proto.return_type
        || !transform_point
            .proto
            .descriptor_is(&format!("({}I)V", resolved.method.proto.parameters[0]))
    {
        return Ok(None);
    }
    let Some(transform_point_resolved) = program.resolve_exact_method(&transform_point)? else {
        return Ok(None);
    };
    let transform_point_code = program.code_item(&transform_point_resolved)?;
    let Some(transform_point_shape) =
        detect_mutable_cubic_transform_point_shape(&transform_point_code)
    else {
        return Ok(None);
    };
    if transform_point_shape.points_field_index != shape.points_field_index {
        return Ok(None);
    }
    if !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        transform_point_shape.transform_method_index,
        "(FF)J",
    )? {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        transform_point_shape.int_bits_to_float_method_index,
        "Ljava/lang/Float;",
        "intBitsToFloat",
        "(I)F",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::CubicTransform {
        receiver_arg: 0,
        transformer_arg: 1,
        points_field_index: shape.points_field_index,
        mutable_cubic_type_index: shape.mutable_cubic_type_index,
        transform_method_index: transform_point_shape.transform_method_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct CubicTransformShape {
    pub(in crate::dex_run) mutable_cubic_type_index: u32,
    pub(in crate::dex_run) float_array_type_index: u32,
    pub(in crate::dex_run) constructor_method_index: u32,
    pub(in crate::dex_run) points_field_index: u32,
    pub(in crate::dex_run) arraycopy_method_index: u32,
    pub(in crate::dex_run) transform_point_method_index: u32,
}

// cite: androidx Cubic.kt#transformed
pub(in crate::dex_run) fn detect_cubic_transform_shape(
    code: &DexCodeItem,
) -> Option<CubicTransformShape> {
    let ins = &code.instructions;
    if code.registers_size != 7 || code.ins_size != 2 || code.outs_size != 5 || ins.len() != 32 {
        return None;
    }
    let fixed = [
        (0, 0x0022),
        (2, 0x0113),
        (3, 0x0008),
        (4, 0x1123),
        (6, 0x2070),
        (8, 0x0010),
        (9, 0x5254),
        (11, 0x2321),
        (12, 0x0412),
        (13, 0x5371),
        (15, 0x4142),
        (16, 0x306e),
        (18, 0x0460),
        (19, 0x2112),
        (20, 0x306e),
        (22, 0x0160),
        (23, 0x4112),
        (24, 0x306e),
        (26, 0x0160),
        (27, 0x6112),
        (28, 0x306e),
        (30, 0x0160),
        (31, 0x0011),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[17] != ins[21] || ins[17] != ins[25] || ins[17] != ins[29] {
        return None;
    }

    Some(CubicTransformShape {
        mutable_cubic_type_index: u32::from(ins[1]),
        float_array_type_index: u32::from(ins[5]),
        constructor_method_index: u32::from(ins[7]),
        points_field_index: u32::from(ins[10]),
        arraycopy_method_index: u32::from(ins[14]),
        transform_point_method_index: u32::from(ins[17]),
    })
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct MutableCubicTransformPointShape {
    pub(in crate::dex_run) points_field_index: u32,
    pub(in crate::dex_run) transform_method_index: u32,
    pub(in crate::dex_run) int_bits_to_float_method_index: u32,
}

// cite: androidx Cubic.kt#transformOnePoint
pub(in crate::dex_run) fn detect_mutable_cubic_transform_point_shape(
    code: &DexCodeItem,
) -> Option<MutableCubicTransformPointShape> {
    let ins = &code.instructions;
    if code.registers_size != 10 || code.ins_size != 3 || code.outs_size != 3 || ins.len() != 37 {
        return None;
    }
    let fixed = [
        (0, 0x7054),
        (2, 0x0144),
        (3, 0x0900),
        (4, 0x02d8),
        (5, 0x0109),
        (6, 0x0344),
        (7, 0x0200),
        (8, 0x3072),
        (10, 0x0318),
        (11, 0x030b),
        (12, 0x0813),
        (13, 0x0020),
        (14, 0x05a4),
        (15, 0x0803),
        (16, 0x5884),
        (17, 0x1071),
        (19, 0x0008),
        (20, 0x080a),
        (21, 0x084b),
        (22, 0x0900),
        (23, 0x0818),
        (24, 0xffff),
        (25, 0xffff),
        (26, 0x0000),
        (27, 0x0000),
        (28, 0x38c0),
        (29, 0x8884),
        (30, 0x1071),
        (32, 0x0008),
        (33, 0x080a),
        (34, 0x084b),
        (35, 0x0200),
        (36, 0x000e),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[18] != ins[31] {
        return None;
    }

    Some(MutableCubicTransformPointShape {
        points_field_index: u32::from(ins[1]),
        transform_method_index: u32::from(ins[9]),
        int_bits_to_float_method_index: u32::from(ins[18]),
    })
}

pub(in crate::dex_run) fn detect_feature_edge_transform_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_feature_edge_transform_shape(code) else {
        return Ok(None);
    };

    let cubics_field = program.field_id(resolved.dex_file_index, shape.cubics_field_index)?;
    if cubics_field.type_descriptor != "Ljava/util/List;" {
        return Ok(None);
    }
    let edge_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.edge_type_index)?;
    if !program.descriptor_matches_type(&edge_descriptor, &resolved.method.proto.return_type) {
        return Ok(None);
    }
    let cubic_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.cubic_type_index)?;
    let cubic_transform =
        program.method_id(resolved.dex_file_index, shape.cubic_transform_method_index)?;
    if cubic_transform.class_descriptor != cubic_descriptor
        || cubic_transform.proto.parameters != resolved.method.proto.parameters
        || !cubic_transform.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let Some(cubic_transform_resolved) = program.resolve_exact_method(&cubic_transform)? else {
        return Ok(None);
    };
    let cubic_transform_code = program.code_item(&cubic_transform_resolved)?;
    if detect_cubic_transform_intrinsic(program, &cubic_transform_resolved, &cubic_transform_code)?
        .is_none()
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_size_method_index,
        "Ljava/util/List;",
        "size",
        "()I",
    )? {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_get_method_index,
        "Ljava/util/List;",
        "get",
        "(I)Ljava/lang/Object;",
    )? {
        return Ok(None);
    }
    let Some(list_fields) = detect_object_array_append_fields_from_method_ref(
        program,
        resolved.dex_file_index,
        shape.list_add_method_index,
    )?
    else {
        return Ok(None);
    };
    let list_factory =
        program.method_id(resolved.dex_file_index, shape.list_factory_method_index)?;
    if !list_factory.proto.parameters.is_empty() || !list_factory.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let list_freeze = program.method_id(resolved.dex_file_index, shape.list_freeze_method_index)?;
    if list_freeze.proto.parameters.len() != 1
        || list_freeze.proto.parameters[0] != list_factory.proto.return_type
        || list_freeze.proto.return_type != list_factory.proto.return_type
    {
        return Ok(None);
    }
    let constructor = program.method_id(resolved.dex_file_index, shape.constructor_method_index)?;
    if constructor.class_descriptor != cubics_field.class_descriptor
        || constructor.name != "<init>"
        || !constructor.proto.descriptor_is("(Ljava/util/List;)V")
    {
        return Ok(None);
    }
    if program.string_value(resolved.dex_file_index, shape.cubics_string_index)? != "cubics" {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::FeatureEdgeTransform {
        receiver_arg: 0,
        transformer_arg: 1,
        cubics_field_index: shape.cubics_field_index,
        edge_type_index: shape.edge_type_index,
        cubic_transform_method_index: shape.cubic_transform_method_index,
        list_freeze_method_index: shape.list_freeze_method_index,
        list_array_field_index: list_fields.array_field_index,
        list_size_field_index: list_fields.size_field_index,
        list_read_only_field_index: list_fields.read_only_field_index,
        list_mod_count_field_index: list_fields.mod_count_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct FeatureEdgeTransformShape {
    pub(in crate::dex_run) list_factory_method_index: u32,
    pub(in crate::dex_run) cubics_field_index: u32,
    pub(in crate::dex_run) list_size_method_index: u32,
    pub(in crate::dex_run) list_get_method_index: u32,
    pub(in crate::dex_run) cubic_type_index: u32,
    pub(in crate::dex_run) cubic_transform_method_index: u32,
    pub(in crate::dex_run) list_add_method_index: u32,
    pub(in crate::dex_run) list_freeze_method_index: u32,
    pub(in crate::dex_run) edge_type_index: u32,
    pub(in crate::dex_run) cubics_string_index: u32,
    pub(in crate::dex_run) constructor_method_index: u32,
}

// cite: androidx Features.kt#Edge, transformed
pub(in crate::dex_run) fn detect_feature_edge_transform_shape(
    code: &DexCodeItem,
) -> Option<FeatureEdgeTransformShape> {
    let ins = &code.instructions;
    if code.registers_size != 7 || code.ins_size != 2 || code.outs_size != 2 || ins.len() != 44 {
        return None;
    }
    let fixed = [
        (0, 0x0071),
        (2, 0x0000),
        (3, 0x000c),
        (4, 0x5154),
        (6, 0x1072),
        (8, 0x0001),
        (9, 0x020a),
        (10, 0x0312),
        (11, 0x2335),
        (12, 0x0012),
        (13, 0x2072),
        (15, 0x0031),
        (16, 0x040c),
        (17, 0x041f),
        (19, 0x206e),
        (21, 0x0064),
        (22, 0x040c),
        (23, 0x206e),
        (25, 0x0040),
        (26, 0x03d8),
        (27, 0x0103),
        (28, 0xef28),
        (29, 0x1071),
        (31, 0x0000),
        (32, 0x060c),
        (33, 0x0022),
        (35, 0x011a),
        (37, 0x2071),
        (39, 0x0016),
        (40, 0x2070),
        (42, 0x0060),
        (43, 0x0011),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }

    Some(FeatureEdgeTransformShape {
        list_factory_method_index: u32::from(ins[1]),
        cubics_field_index: u32::from(ins[5]),
        list_size_method_index: u32::from(ins[7]),
        list_get_method_index: u32::from(ins[14]),
        cubic_type_index: u32::from(ins[18]),
        cubic_transform_method_index: u32::from(ins[20]),
        list_add_method_index: u32::from(ins[24]),
        list_freeze_method_index: u32::from(ins[30]),
        edge_type_index: u32::from(ins[34]),
        cubics_string_index: u32::from(ins[36]),
        constructor_method_index: u32::from(ins[41]),
    })
}

pub(in crate::dex_run) fn detect_feature_corner_transform_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_feature_corner_transform_shape(code) else {
        return Ok(None);
    };

    let cubics_field = program.field_id(resolved.dex_file_index, shape.cubics_field_index)?;
    if cubics_field.type_descriptor != "Ljava/util/List;" {
        return Ok(None);
    }
    let corner_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.corner_type_index)?;
    if !program.descriptor_matches_type(&corner_descriptor, &resolved.method.proto.return_type) {
        return Ok(None);
    }
    let vertex_field = program.field_id(resolved.dex_file_index, shape.vertex_field_index)?;
    let rounded_center_field =
        program.field_id(resolved.dex_file_index, shape.rounded_center_field_index)?;
    let convex_field = program.field_id(resolved.dex_file_index, shape.convex_field_index)?;
    if vertex_field.class_descriptor != corner_descriptor
        || rounded_center_field.class_descriptor != corner_descriptor
        || convex_field.class_descriptor != corner_descriptor
        || vertex_field.type_descriptor != "J"
        || rounded_center_field.type_descriptor != "J"
        || convex_field.type_descriptor != "Z"
    {
        return Ok(None);
    }
    let cubic_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.cubic_type_index)?;
    let cubic_transform =
        program.method_id(resolved.dex_file_index, shape.cubic_transform_method_index)?;
    if cubic_transform.class_descriptor != cubic_descriptor
        || cubic_transform.proto.parameters != resolved.method.proto.parameters
        || !cubic_transform.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let Some(cubic_transform_resolved) = program.resolve_exact_method(&cubic_transform)? else {
        return Ok(None);
    };
    let cubic_transform_code = program.code_item(&cubic_transform_resolved)?;
    if detect_cubic_transform_intrinsic(program, &cubic_transform_resolved, &cubic_transform_code)?
        .is_none()
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_size_method_index,
        "Ljava/util/List;",
        "size",
        "()I",
    )? {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_get_method_index,
        "Ljava/util/List;",
        "get",
        "(I)Ljava/lang/Object;",
    )? {
        return Ok(None);
    }
    let Some(list_fields) = detect_object_array_append_fields_from_method_ref(
        program,
        resolved.dex_file_index,
        shape.list_add_method_index,
    )?
    else {
        return Ok(None);
    };
    let list_factory =
        program.method_id(resolved.dex_file_index, shape.list_factory_method_index)?;
    if !list_factory.proto.parameters.is_empty() || !list_factory.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let list_freeze = program.method_id(resolved.dex_file_index, shape.list_freeze_method_index)?;
    if list_freeze.proto.parameters.len() != 1
        || list_freeze.proto.parameters[0] != list_factory.proto.return_type
        || list_freeze.proto.return_type != list_factory.proto.return_type
    {
        return Ok(None);
    }
    let point_transform =
        program.method_id(resolved.dex_file_index, shape.point_transform_method_index)?;
    if point_transform.proto.parameters.len() != 2
        || point_transform.proto.parameters[0] != "J"
        || point_transform.proto.parameters[1] != resolved.method.proto.parameters[0]
        || point_transform.proto.return_type != "J"
    {
        return Ok(None);
    }
    let Some(point_transform_resolved) = program.resolve_exact_method(&point_transform)? else {
        return Ok(None);
    };
    let point_transform_code = program.code_item(&point_transform_resolved)?;
    let Some(point_transform_shape) = detect_packed_point_transform_shape(&point_transform_code)
    else {
        return Ok(None);
    };
    if !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        point_transform_shape.x_method_index,
        "(J)F",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        point_transform_shape.y_method_index,
        "(J)F",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        point_transform_shape.transform_method_index,
        "(FF)J",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        point_transform_shape.int_bits_to_float_method_index,
        "Ljava/lang/Float;",
        "intBitsToFloat",
        "(I)F",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        point_transform_shape.pack_method_index,
        "(FF)J",
    )? {
        return Ok(None);
    }
    let constructor = program.method_id(resolved.dex_file_index, shape.constructor_method_index)?;
    if constructor.class_descriptor != corner_descriptor
        || constructor.name != "<init>"
        || !constructor.proto.descriptor_is("(Ljava/util/List;JJZ)V")
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::FeatureCornerTransform {
        receiver_arg: 0,
        transformer_arg: 1,
        cubics_field_index: shape.cubics_field_index,
        vertex_field_index: shape.vertex_field_index,
        rounded_center_field_index: shape.rounded_center_field_index,
        convex_field_index: shape.convex_field_index,
        corner_type_index: shape.corner_type_index,
        cubic_transform_method_index: shape.cubic_transform_method_index,
        point_transform_method_index: point_transform_shape.transform_method_index,
        list_freeze_method_index: shape.list_freeze_method_index,
        list_array_field_index: list_fields.array_field_index,
        list_size_field_index: list_fields.size_field_index,
        list_read_only_field_index: list_fields.read_only_field_index,
        list_mod_count_field_index: list_fields.mod_count_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct FeatureCornerTransformShape {
    pub(in crate::dex_run) list_factory_method_index: u32,
    pub(in crate::dex_run) cubics_field_index: u32,
    pub(in crate::dex_run) list_size_method_index: u32,
    pub(in crate::dex_run) list_get_method_index: u32,
    pub(in crate::dex_run) cubic_type_index: u32,
    pub(in crate::dex_run) cubic_transform_method_index: u32,
    pub(in crate::dex_run) list_add_method_index: u32,
    pub(in crate::dex_run) list_freeze_method_index: u32,
    pub(in crate::dex_run) vertex_field_index: u32,
    pub(in crate::dex_run) point_transform_method_index: u32,
    pub(in crate::dex_run) rounded_center_field_index: u32,
    pub(in crate::dex_run) corner_type_index: u32,
    pub(in crate::dex_run) convex_field_index: u32,
    pub(in crate::dex_run) constructor_method_index: u32,
}

// cite: androidx Features.kt#Corner, transformed
pub(in crate::dex_run) fn detect_feature_corner_transform_shape(
    code: &DexCodeItem,
) -> Option<FeatureCornerTransformShape> {
    let ins = &code.instructions;
    if code.registers_size != 13 || code.ins_size != 2 || code.outs_size != 7 || ins.len() != 53 {
        return None;
    }
    let fixed = [
        (0, 0x0071),
        (2, 0x0000),
        (3, 0x000c),
        (4, 0xb154),
        (6, 0x1072),
        (8, 0x0001),
        (9, 0x020a),
        (10, 0x0312),
        (11, 0x2335),
        (12, 0x0012),
        (13, 0x2072),
        (15, 0x0031),
        (16, 0x040c),
        (17, 0x041f),
        (19, 0x206e),
        (21, 0x00c4),
        (22, 0x040c),
        (23, 0x206e),
        (25, 0x0040),
        (26, 0x03d8),
        (27, 0x0103),
        (28, 0xef28),
        (29, 0x1071),
        (31, 0x0000),
        (32, 0x050c),
        (33, 0xb053),
        (35, 0x3071),
        (37, 0x0c10),
        (38, 0x060b),
        (39, 0xb053),
        (41, 0x3071),
        (43, 0x0c10),
        (44, 0x080b),
        (45, 0x0422),
        (47, 0xba55),
        (49, 0x0776),
        (51, 0x0004),
        (52, 0x0411),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[36] != ins[42] {
        return None;
    }

    Some(FeatureCornerTransformShape {
        list_factory_method_index: u32::from(ins[1]),
        cubics_field_index: u32::from(ins[5]),
        list_size_method_index: u32::from(ins[7]),
        list_get_method_index: u32::from(ins[14]),
        cubic_type_index: u32::from(ins[18]),
        cubic_transform_method_index: u32::from(ins[20]),
        list_add_method_index: u32::from(ins[24]),
        list_freeze_method_index: u32::from(ins[30]),
        vertex_field_index: u32::from(ins[34]),
        point_transform_method_index: u32::from(ins[36]),
        rounded_center_field_index: u32::from(ins[40]),
        corner_type_index: u32::from(ins[46]),
        convex_field_index: u32::from(ins[48]),
        constructor_method_index: u32::from(ins[50]),
    })
}

pub(in crate::dex_run) fn detect_feature_distance_squared_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_feature_distance_squared_shape(code) else {
        return Ok(None);
    };
    if resolved.method.proto.parameters.len() != 2
        || resolved.method.proto.parameters[0] != resolved.method.proto.parameters[1]
        || resolved.method.proto.return_type != "F"
    {
        return Ok(None);
    }
    if program.string_value(resolved.dex_file_index, shape.left_string_index)? != "f1"
        || program.string_value(resolved.dex_file_index, shape.right_string_index)? != "f2"
    {
        return Ok(None);
    }
    let feature_descriptor = &resolved.method.proto.parameters[0];
    let corner_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.corner_type_index)?;
    let cubic_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.cubic_type_index)?;
    if !program.descriptor_matches_type(&corner_descriptor, feature_descriptor) {
        return Ok(None);
    }
    let convex_field = program.field_id(resolved.dex_file_index, shape.convex_field_index)?;
    let cubics_field = program.field_id(resolved.dex_file_index, shape.cubics_field_index)?;
    let cubic_points_field =
        program.field_id(resolved.dex_file_index, shape.cubic_points_field_index)?;
    if convex_field.class_descriptor != corner_descriptor
        || convex_field.type_descriptor != "Z"
        || cubics_field.class_descriptor.as_str() != feature_descriptor.as_str()
        || cubics_field.type_descriptor != "Ljava/util/List;"
        || cubic_points_field.class_descriptor != cubic_descriptor
        || cubic_points_field.type_descriptor != "[F"
    {
        return Ok(None);
    }
    if !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        shape.null_check_method_index,
        "(Ljava/lang/Object;Ljava/lang/String;)V",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        shape.list_first_method_index,
        "(Ljava/util/List;)Ljava/lang/Object;",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        shape.list_last_method_index,
        "(Ljava/util/List;)Ljava/lang/Object;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_anchor_x_method_index,
        &cubic_descriptor,
        "a",
        "()F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_anchor_y_method_index,
        &cubic_descriptor,
        "b",
        "()F",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::FeatureDistanceSquared {
        left_arg: 0,
        right_arg: 1,
        corner_type_index: shape.corner_type_index,
        convex_field_index: shape.convex_field_index,
        cubics_field_index: shape.cubics_field_index,
        cubic_points_field_index: shape.cubic_points_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct FeatureDistanceSquaredShape {
    pub(in crate::dex_run) left_string_index: u32,
    pub(in crate::dex_run) right_string_index: u32,
    pub(in crate::dex_run) null_check_method_index: u32,
    pub(in crate::dex_run) corner_type_index: u32,
    pub(in crate::dex_run) convex_field_index: u32,
    pub(in crate::dex_run) cubics_field_index: u32,
    pub(in crate::dex_run) cubic_type_index: u32,
    pub(in crate::dex_run) cubic_points_field_index: u32,
    pub(in crate::dex_run) list_first_method_index: u32,
    pub(in crate::dex_run) list_last_method_index: u32,
    pub(in crate::dex_run) cubic_anchor_x_method_index: u32,
    pub(in crate::dex_run) cubic_anchor_y_method_index: u32,
}

// cite: androidx FeatureMapping.kt#featureDistSquared, featureRepresentativePoint
// cite: androidx Point.kt#getDistanceSquared
pub(in crate::dex_run) fn detect_feature_distance_squared_shape(
    code: &DexCodeItem,
) -> Option<FeatureDistanceSquaredShape> {
    let ins = &code.instructions;
    if code.registers_size != 7 || code.ins_size != 2 || code.outs_size != 2 || ins.len() != 136 {
        return None;
    }
    let fixed = [
        (0, 0x001a),
        (2, 0x2071),
        (4, 0x0005),
        (5, 0x001a),
        (7, 0x2071),
        (9, 0x0006),
        (10, 0x5020),
        (12, 0x0038),
        (13, 0x0016),
        (14, 0x6020),
        (16, 0x0038),
        (17, 0x0012),
        (18, 0x5007),
        (19, 0x001f),
        (21, 0x6107),
        (22, 0x011f),
        (24, 0x0055),
        (26, 0x1155),
        (28, 0x1032),
        (29, 0x0006),
        (30, 0x0514),
        (31, 0xffff),
        (32, 0x7f7f),
        (33, 0x050f),
        (34, 0x5554),
        (36, 0x1071),
        (38, 0x0005),
        (39, 0x000c),
        (40, 0x001f),
        (42, 0x0054),
        (44, 0x0112),
        (45, 0x0044),
        (46, 0x0100),
        (47, 0x1071),
        (49, 0x0005),
        (50, 0x020c),
        (51, 0x021f),
        (53, 0x106e),
        (55, 0x0002),
        (56, 0x020a),
        (57, 0x02c6),
        (58, 0x0015),
        (59, 0x4000),
        (60, 0x02c9),
        (61, 0x1071),
        (63, 0x0005),
        (64, 0x030c),
        (65, 0x031f),
        (67, 0x3354),
        (69, 0x1412),
        (70, 0x0344),
        (71, 0x0403),
        (72, 0x1071),
        (74, 0x0005),
        (75, 0x050c),
        (76, 0x051f),
        (78, 0x106e),
        (80, 0x0005),
        (81, 0x050a),
        (82, 0x35c6),
        (83, 0x05c9),
        (84, 0x6654),
        (86, 0x1071),
        (88, 0x0006),
        (89, 0x030c),
        (90, 0x031f),
        (92, 0x3354),
        (94, 0x0144),
        (95, 0x0103),
        (96, 0x1071),
        (98, 0x0006),
        (99, 0x030c),
        (100, 0x031f),
        (102, 0x106e),
        (104, 0x0003),
        (105, 0x030a),
        (106, 0x13c6),
        (107, 0x03c9),
        (108, 0x1071),
        (110, 0x0006),
        (111, 0x010c),
        (112, 0x011f),
        (114, 0x1154),
        (116, 0x0144),
        (117, 0x0401),
        (118, 0x1071),
        (120, 0x0006),
        (121, 0x060c),
        (122, 0x061f),
        (124, 0x106e),
        (126, 0x0006),
        (127, 0x060a),
        (128, 0x16c6),
        (129, 0x06c9),
        (130, 0x32c7),
        (131, 0x65c7),
        (132, 0x22c8),
        (133, 0x55c8),
        (134, 0x25c6),
        (135, 0x050f),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[3] != ins[8] {
        return None;
    }
    for index in [15, 20, 23] {
        if ins[index] != ins[11] {
            return None;
        }
    }
    if ins[27] != ins[25] || ins[85] != ins[35] {
        return None;
    }
    for index in [62, 87, 109] {
        if ins[index] != ins[37] {
            return None;
        }
    }
    for index in [52, 66, 77, 91, 101, 113, 123] {
        if ins[index] != ins[41] {
            return None;
        }
    }
    for index in [68, 93, 115] {
        if ins[index] != ins[43] {
            return None;
        }
    }
    for index in [73, 97, 119] {
        if ins[index] != ins[48] {
            return None;
        }
    }
    if ins[103] != ins[54] || ins[125] != ins[79] {
        return None;
    }

    Some(FeatureDistanceSquaredShape {
        left_string_index: u32::from(ins[1]),
        right_string_index: u32::from(ins[6]),
        null_check_method_index: u32::from(ins[3]),
        corner_type_index: u32::from(ins[11]),
        convex_field_index: u32::from(ins[25]),
        cubics_field_index: u32::from(ins[35]),
        cubic_type_index: u32::from(ins[41]),
        cubic_points_field_index: u32::from(ins[43]),
        list_first_method_index: u32::from(ins[37]),
        list_last_method_index: u32::from(ins[48]),
        cubic_anchor_x_method_index: u32::from(ins[54]),
        cubic_anchor_y_method_index: u32::from(ins[79]),
    })
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct PackedPointTransformShape {
    pub(in crate::dex_run) x_method_index: u32,
    pub(in crate::dex_run) y_method_index: u32,
    pub(in crate::dex_run) transform_method_index: u32,
    pub(in crate::dex_run) int_bits_to_float_method_index: u32,
    pub(in crate::dex_run) pack_method_index: u32,
}

// cite: androidx Features.kt#Corner, transformed
pub(in crate::dex_run) fn detect_packed_point_transform_shape(
    code: &DexCodeItem,
) -> Option<PackedPointTransformShape> {
    let ins = &code.instructions;
    if code.registers_size != 5 || code.ins_size != 3 || code.outs_size != 3 || ins.len() != 37 {
        return None;
    }
    let fixed = [
        (0, 0x2071),
        (2, 0x0032),
        (3, 0x000a),
        (4, 0x2071),
        (6, 0x0032),
        (7, 0x020a),
        (8, 0x3072),
        (10, 0x0204),
        (11, 0x020b),
        (12, 0x0413),
        (13, 0x0020),
        (14, 0x00a4),
        (15, 0x0402),
        (16, 0x0484),
        (17, 0x1071),
        (19, 0x0004),
        (20, 0x040a),
        (21, 0x0018),
        (22, 0xffff),
        (23, 0xffff),
        (24, 0x0000),
        (25, 0x0000),
        (26, 0x02c0),
        (27, 0x2284),
        (28, 0x1071),
        (30, 0x0002),
        (31, 0x020a),
        (32, 0x2071),
        (34, 0x0024),
        (35, 0x020b),
        (36, 0x0210),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[18] != ins[29] {
        return None;
    }

    Some(PackedPointTransformShape {
        x_method_index: u32::from(ins[1]),
        y_method_index: u32::from(ins[5]),
        transform_method_index: u32::from(ins[9]),
        int_bits_to_float_method_index: u32::from(ins[18]),
        pack_method_index: u32::from(ins[33]),
    })
}

pub(in crate::dex_run) fn detect_rounded_polygon_transform_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_rounded_polygon_transform_shape(code) else {
        return Ok(None);
    };
    let features_field = program.field_id(resolved.dex_file_index, shape.features_field_index)?;
    let center_x_field = program.field_id(resolved.dex_file_index, shape.center_x_field_index)?;
    let center_y_field = program.field_id(resolved.dex_file_index, shape.center_y_field_index)?;
    if features_field.class_descriptor != resolved.class_descriptor
        || center_x_field.class_descriptor != resolved.class_descriptor
        || center_y_field.class_descriptor != resolved.class_descriptor
        || features_field.type_descriptor != "Ljava/util/AbstractList;"
        || center_x_field.type_descriptor != "F"
        || center_y_field.type_descriptor != "F"
    {
        return Ok(None);
    }
    let feature_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.feature_type_index)?;
    let feature_transform = program.method_id(
        resolved.dex_file_index,
        shape.feature_transform_method_index,
    )?;
    if feature_transform.class_descriptor != feature_descriptor
        || feature_transform.proto.parameters != resolved.method.proto.parameters
        || !program
            .descriptor_matches_type(&feature_transform.proto.return_type, &feature_descriptor)
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_size_method_index,
        "Ljava/util/List;",
        "size",
        "()I",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_get_method_index,
        "Ljava/util/List;",
        "get",
        "(I)Ljava/lang/Object;",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        shape.float_pack_method_index,
        "(FF)J",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        shape.center_x_method_index,
        "(J)F",
    )? || !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        shape.center_y_method_index,
        "(J)F",
    )? {
        return Ok(None);
    }
    let packed_point_transform = program.method_id(
        resolved.dex_file_index,
        shape.packed_point_transform_method_index,
    )?;
    let Some(point_transform_resolved) = program.resolve_exact_method(&packed_point_transform)?
    else {
        return Ok(None);
    };
    let point_transform_code = program.code_item(&point_transform_resolved)?;
    let Some(point_transform_shape) = detect_packed_point_transform_shape(&point_transform_code)
    else {
        return Ok(None);
    };
    if !method_ref_proto_matches(
        program,
        resolved.dex_file_index,
        point_transform_shape.transform_method_index,
        "(FF)J",
    )? {
        return Ok(None);
    }
    let Some(list_fields) = detect_object_array_append_fields_from_method_ref(
        program,
        resolved.dex_file_index,
        shape.list_add_method_index,
    )?
    else {
        return Ok(None);
    };
    let list_factory =
        program.method_id(resolved.dex_file_index, shape.list_factory_method_index)?;
    if !list_factory.proto.parameters.is_empty() || !list_factory.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let list_freeze = program.method_id(resolved.dex_file_index, shape.list_freeze_method_index)?;
    if list_freeze.proto.parameters.len() != 1
        || list_freeze.proto.parameters[0] != list_factory.proto.return_type
        || list_freeze.proto.return_type != list_factory.proto.return_type
    {
        return Ok(None);
    }
    let constructor = program.method_id(resolved.dex_file_index, shape.constructor_method_index)?;
    let polygon_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.polygon_type_index)?;
    if !program.descriptor_matches_type(&polygon_descriptor, &resolved.method.proto.return_type) {
        return Ok(None);
    }
    if constructor.class_descriptor != resolved.method.proto.return_type
        || constructor.name != "<init>"
        || !constructor
            .proto
            .descriptor_is("(Ljava/util/AbstractList;FF)V")
    {
        return Ok(None);
    }
    let Some(constructor_resolved) = program.resolve_exact_method(&constructor)? else {
        return Ok(None);
    };
    let constructor_code = program.code_item(&constructor_resolved)?;
    if detect_rounded_polygon_constructor_intrinsic(
        program,
        &constructor_resolved,
        &constructor_code,
    )?
    .is_none()
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::RoundedPolygonTransform {
        receiver_arg: 0,
        transformer_arg: 1,
        features_field_index: shape.features_field_index,
        center_x_field_index: shape.center_x_field_index,
        center_y_field_index: shape.center_y_field_index,
        feature_transform_method_index: shape.feature_transform_method_index,
        point_transform_method_index: point_transform_shape.transform_method_index,
        constructor_method_index: shape.constructor_method_index,
        list_freeze_method_index: shape.list_freeze_method_index,
        list_array_field_index: list_fields.array_field_index,
        list_size_field_index: list_fields.size_field_index,
        list_read_only_field_index: list_fields.read_only_field_index,
        list_mod_count_field_index: list_fields.mod_count_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct RoundedPolygonTransformShape {
    pub(in crate::dex_run) center_x_field_index: u32,
    pub(in crate::dex_run) center_y_field_index: u32,
    pub(in crate::dex_run) float_pack_method_index: u32,
    pub(in crate::dex_run) packed_point_transform_method_index: u32,
    pub(in crate::dex_run) list_factory_method_index: u32,
    pub(in crate::dex_run) features_field_index: u32,
    pub(in crate::dex_run) list_size_method_index: u32,
    pub(in crate::dex_run) list_get_method_index: u32,
    pub(in crate::dex_run) feature_type_index: u32,
    pub(in crate::dex_run) feature_transform_method_index: u32,
    pub(in crate::dex_run) list_add_method_index: u32,
    pub(in crate::dex_run) list_freeze_method_index: u32,
    pub(in crate::dex_run) center_x_method_index: u32,
    pub(in crate::dex_run) center_y_method_index: u32,
    pub(in crate::dex_run) polygon_type_index: u32,
    pub(in crate::dex_run) constructor_method_index: u32,
}

// cite: androidx RoundedPolygon.kt#transformed
pub(in crate::dex_run) fn detect_rounded_polygon_transform_shape(
    code: &DexCodeItem,
) -> Option<RoundedPolygonTransformShape> {
    let ins = &code.instructions;
    if code.registers_size != 9 || code.ins_size != 2 || code.outs_size != 4 || ins.len() != 59 {
        return None;
    }
    let fixed = [
        (0, 0x7052),
        (2, 0x7152),
        (4, 0x2071),
        (8, 0x3071),
        (12, 0x0071),
        (16, 0x7354),
        (18, 0x1072),
        (21, 0x040a),
        (22, 0x0512),
        (23, 0x4535),
        (24, 0x0012),
        (25, 0x2072),
        (29, 0x061f),
        (31, 0x206e),
        (34, 0x060c),
        (35, 0x206e),
        (37, 0x0062),
        (38, 0x05d8),
        (39, 0x0105),
        (40, 0xef28),
        (41, 0x1071),
        (45, 0x2071),
        (49, 0x2071),
        (53, 0x0122),
        (55, 0x4070),
        (58, 0x0111),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    Some(RoundedPolygonTransformShape {
        center_x_field_index: u32::from(ins[1]),
        center_y_field_index: u32::from(ins[3]),
        float_pack_method_index: u32::from(ins[5]),
        packed_point_transform_method_index: u32::from(ins[9]),
        list_factory_method_index: u32::from(ins[13]),
        features_field_index: u32::from(ins[17]),
        list_size_method_index: u32::from(ins[19]),
        list_get_method_index: u32::from(ins[26]),
        feature_type_index: u32::from(ins[30]),
        feature_transform_method_index: u32::from(ins[32]),
        list_add_method_index: u32::from(ins[36]),
        list_freeze_method_index: u32::from(ins[42]),
        center_x_method_index: u32::from(ins[46]),
        center_y_method_index: u32::from(ins[50]),
        polygon_type_index: u32::from(ins[54]),
        constructor_method_index: u32::from(ins[56]),
    })
}

pub(in crate::dex_run) fn detect_rounded_polygon_bounds_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_rounded_polygon_bounds_shape(code) else {
        return Ok(None);
    };
    if program.type_descriptor(resolved.dex_file_index, shape.float_array_type_index)? != "[F" {
        return Ok(None);
    }
    let cubics_field = program.field_id(resolved.dex_file_index, shape.cubics_field_index)?;
    if cubics_field.class_descriptor != resolved.method.proto.parameters[0]
        || !cubics_field.type_descriptor.starts_with('L')
    {
        return Ok(None);
    }
    let cubic_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.cubic_type_index)?;
    let cubic_points_field =
        program.field_id(resolved.dex_file_index, shape.cubic_points_field_index)?;
    if cubic_points_field.class_descriptor != cubic_descriptor
        || cubic_points_field.type_descriptor != "[F"
    {
        return Ok(None);
    }
    let builder_size =
        program.method_id(resolved.dex_file_index, shape.builder_size_method_index)?;
    let builder_get = program.method_id(resolved.dex_file_index, shape.builder_get_method_index)?;
    if !builder_size.class_descriptor.starts_with('L')
        || builder_size.name != "a"
        || !builder_size.proto.descriptor_is("()I")
        || !builder_get.class_descriptor.starts_with('L')
        || builder_get.name != "get"
        || !builder_get.proto.descriptor_is("(I)Ljava/lang/Object;")
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.get_class_method_index,
        "Ljava/lang/Object;",
        "getClass",
        "()Ljava/lang/Class;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_zero_length_method_index,
        &cubic_descriptor,
        "f",
        "()Z",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_anchor_x_method_index,
        &cubic_descriptor,
        "a",
        "()F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_anchor_y_method_index,
        &cubic_descriptor,
        "b",
        "()F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.math_min_method_index,
        "Ljava/lang/Math;",
        "min",
        "(FF)F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.math_max_method_index,
        "Ljava/lang/Math;",
        "max",
        "(FF)F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.exception_constructor_method_index,
        "Ljava/lang/IllegalArgumentException;",
        "<init>",
        "(Ljava/lang/String;)V",
    )? {
        return Ok(None);
    }
    if program.type_descriptor(resolved.dex_file_index, shape.exception_type_index)?
        != "Ljava/lang/IllegalArgumentException;"
        || program.string_value(resolved.dex_file_index, shape.required_bounds_string_index)?
            != "Required bounds size of 4"
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::RoundedPolygonBounds {
        polygon_arg: 0,
        bounds_arg: 1,
        mask_arg: 2,
        cubics_field_index: shape.cubics_field_index,
        cubic_points_field_index: shape.cubic_points_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct RoundedPolygonBoundsShape {
    pub(in crate::dex_run) float_array_type_index: u32,
    pub(in crate::dex_run) get_class_method_index: u32,
    pub(in crate::dex_run) cubics_field_index: u32,
    pub(in crate::dex_run) builder_size_method_index: u32,
    pub(in crate::dex_run) builder_get_method_index: u32,
    pub(in crate::dex_run) cubic_type_index: u32,
    pub(in crate::dex_run) cubic_zero_length_method_index: u32,
    pub(in crate::dex_run) cubic_points_field_index: u32,
    pub(in crate::dex_run) cubic_anchor_x_method_index: u32,
    pub(in crate::dex_run) cubic_anchor_y_method_index: u32,
    pub(in crate::dex_run) math_min_method_index: u32,
    pub(in crate::dex_run) math_max_method_index: u32,
    pub(in crate::dex_run) exception_type_index: u32,
    pub(in crate::dex_run) required_bounds_string_index: u32,
    pub(in crate::dex_run) exception_constructor_method_index: u32,
}

// cite: androidx RoundedPolygon.kt#calculateBounds
// cite: androidx Cubic.kt#calculateBounds, zeroLength
pub(in crate::dex_run) fn detect_rounded_polygon_bounds_shape(
    code: &DexCodeItem,
) -> Option<RoundedPolygonBoundsShape> {
    let ins = &code.instructions;
    if code.registers_size != 20 || code.ins_size != 3 || code.outs_size != 2 || ins.len() != 242 {
        return None;
    }
    let fixed = [
        (0, 0x1012),
        (2, 0x0113),
        (3, 0x4212),
        (4, 0x0138),
        (5, 0x0005),
        (6, 0x2123),
        (8, 0x0328),
        (9, 0x0108),
        (10, 0x0012),
        (11, 0x0174),
        (13, 0x0011),
        (14, 0x1321),
        (15, 0x2334),
        (16, 0x00db),
        (17, 0x0308),
        (18, 0x0011),
        (19, 0x3354),
        (21, 0x106e),
        (23, 0x0003),
        (24, 0x040a),
        (25, 0x1512),
        (26, 0x0614),
        (27, 0xffff),
        (28, 0x7f7f),
        (29, 0x0712),
        (34, 0x2b12),
        (35, 0x3c12),
        (36, 0x4a35),
        (37, 0x00b7),
        (38, 0x206e),
        (40, 0x00a3),
        (41, 0x0d0c),
        (42, 0x0d1f),
        (44, 0x106e),
        (46, 0x000d),
        (47, 0x106e),
        (49, 0x000d),
        (50, 0x0e0a),
        (51, 0xdf54),
        (53, 0x0e38),
        (54, 0x001b),
        (71, 0x1002),
        (72, 0x0000),
        (73, 0x1302),
        (74, 0x0002),
        (75, 0x1102),
        (76, 0x0007),
        (77, 0x1202),
        (78, 0x000b),
        (79, 0x6a28),
        (84, 0x106e),
        (86, 0x000d),
        (88, 0x2071),
        (90, 0x000e),
        (96, 0x106e),
        (98, 0x000d),
        (100, 0x2071),
        (102, 0x002e),
        (108, 0x106e),
        (110, 0x000d),
        (112, 0x2071),
        (114, 0x007e),
        (118, 0x106e),
        (120, 0x000d),
        (122, 0x2071),
        (124, 0x00de),
        (209, 0x0ad8),
        (210, 0x010a),
        (211, 0x0702),
        (212, 0x0011),
        (213, 0x0202),
        (214, 0x0013),
        (215, 0x0002),
        (216, 0x0010),
        (217, 0x0029),
        (218, 0xff49),
        (219, 0x1002),
        (220, 0x0000),
        (221, 0x1102),
        (222, 0x0007),
        (223, 0x1202),
        (224, 0x000b),
        (233, 0x0111),
        (234, 0x0022),
        (236, 0x011a),
        (238, 0x2070),
        (240, 0x0010),
        (241, 0x0027),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[12] != ins[45] || ins[85] != ins[109] || ins[97] != ins[119] {
        return None;
    }
    for index in [101, 133, 137, 148, 152, 188, 194] {
        if ins[index] != ins[89] {
            return None;
        }
    }
    for index in [123, 162, 166, 176, 180, 200, 206] {
        if ins[index] != ins[113] {
            return None;
        }
    }

    Some(RoundedPolygonBoundsShape {
        float_array_type_index: u32::from(ins[7]),
        get_class_method_index: u32::from(ins[12]),
        cubics_field_index: u32::from(ins[20]),
        builder_size_method_index: u32::from(ins[22]),
        builder_get_method_index: u32::from(ins[39]),
        cubic_type_index: u32::from(ins[43]),
        cubic_zero_length_method_index: u32::from(ins[48]),
        cubic_points_field_index: u32::from(ins[52]),
        cubic_anchor_x_method_index: u32::from(ins[85]),
        cubic_anchor_y_method_index: u32::from(ins[97]),
        math_min_method_index: u32::from(ins[89]),
        math_max_method_index: u32::from(ins[113]),
        exception_type_index: u32::from(ins[235]),
        required_bounds_string_index: u32::from(ins[237]),
        exception_constructor_method_index: u32::from(ins[239]),
    })
}

pub(in crate::dex_run) fn detect_rounded_polygon_normalized_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    if resolved.method.proto.return_type != resolved.class_descriptor {
        return Ok(None);
    }
    let Some(shape) = detect_rounded_polygon_normalized_shape(code) else {
        return Ok(None);
    };
    let bounds_method = program.method_id(resolved.dex_file_index, shape.bounds_method_index)?;
    if bounds_method.class_descriptor != resolved.class_descriptor
        || bounds_method.proto.parameters
            != [
                resolved.class_descriptor.clone(),
                "[F".to_owned(),
                "I".to_owned(),
            ]
        || bounds_method.proto.return_type != "[F"
    {
        return Ok(None);
    }
    let Some(MethodIntrinsic::RoundedPolygonBounds { .. }) =
        method_ref_intrinsic(program, resolved.dex_file_index, shape.bounds_method_index)?
    else {
        return Ok(None);
    };
    let transformer_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.transformer_type_index)?;
    if !transformer_descriptor.starts_with('L') {
        return Ok(None);
    }
    let constructor = program.method_id(
        resolved.dex_file_index,
        shape.transformer_constructor_method_index,
    )?;
    if constructor.class_descriptor != transformer_descriptor
        || constructor.name != "<init>"
        || !constructor.proto.descriptor_is("(FFF)V")
    {
        return Ok(None);
    }
    let transform = program.method_id(resolved.dex_file_index, shape.transform_method_index)?;
    if transform.class_descriptor != resolved.class_descriptor
        || transform.proto.parameters.len() != 1
        || !transform.proto.parameters[0].starts_with('L')
        || transform.proto.return_type != resolved.class_descriptor
    {
        return Ok(None);
    }
    let Some(MethodIntrinsic::RoundedPolygonTransform { .. }) = method_ref_intrinsic(
        program,
        resolved.dex_file_index,
        shape.transform_method_index,
    )?
    else {
        return Ok(None);
    };
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.math_max_method_index,
        "Ljava/lang/Math;",
        "max",
        "(FF)F",
    )? {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::RoundedPolygonNormalized {
        receiver_arg: 0,
        bounds_method_index: shape.bounds_method_index,
        transformer_type_index: shape.transformer_type_index,
        transformer_constructor_method_index: shape.transformer_constructor_method_index,
        transform_method_index: shape.transform_method_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct RoundedPolygonNormalizedShape {
    pub(in crate::dex_run) bounds_method_index: u32,
    pub(in crate::dex_run) math_max_method_index: u32,
    pub(in crate::dex_run) transformer_type_index: u32,
    pub(in crate::dex_run) transformer_constructor_method_index: u32,
    pub(in crate::dex_run) transform_method_index: u32,
}

// cite: androidx RoundedPolygon.kt#normalized
pub(in crate::dex_run) fn detect_rounded_polygon_normalized_shape(
    code: &DexCodeItem,
) -> Option<RoundedPolygonNormalizedShape> {
    let ins = &code.instructions;
    if code.registers_size != 8 || code.ins_size != 1 || code.outs_size != 4 || ins.len() != 46 {
        return None;
    }
    let fixed = [
        (0, 0x0012),
        (1, 0x3112),
        (2, 0x3071),
        (4, 0x0107),
        (5, 0x000c),
        (6, 0x2212),
        (7, 0x0344),
        (8, 0x0200),
        (9, 0x0412),
        (10, 0x0544),
        (11, 0x0400),
        (12, 0x53c7),
        (13, 0x0144),
        (14, 0x0100),
        (15, 0x1512),
        (16, 0x0644),
        (17, 0x0500),
        (18, 0x61c7),
        (19, 0x2071),
        (21, 0x0013),
        (22, 0x060a),
        (23, 0x03a7),
        (24, 0x0306),
        (25, 0x2282),
        (26, 0x23c9),
        (27, 0x0444),
        (28, 0x0400),
        (29, 0x43c7),
        (30, 0x01a7),
        (31, 0x0106),
        (32, 0x21c9),
        (33, 0x0044),
        (34, 0x0500),
        (35, 0x01c7),
        (36, 0x0022),
        (38, 0x4070),
        (40, 0x1630),
        (41, 0x206e),
        (43, 0x0007),
        (44, 0x000c),
        (45, 0x0011),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }

    Some(RoundedPolygonNormalizedShape {
        bounds_method_index: u32::from(ins[3]),
        math_max_method_index: u32::from(ins[20]),
        transformer_type_index: u32::from(ins[37]),
        transformer_constructor_method_index: u32::from(ins[39]),
        transform_method_index: u32::from(ins[42]),
    })
}

pub(in crate::dex_run) fn detect_rounded_polygon_constructor_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    if resolved.method.name != "<init>" || resolved.method.proto.return_type != "V" {
        return Ok(None);
    }
    let Some(shape) = detect_rounded_polygon_constructor_shape(code) else {
        return Ok(None);
    };
    if program.string_value(resolved.dex_file_index, shape.features_string_index)? != "features" {
        return Ok(None);
    }
    let features_field = program.field_id(resolved.dex_file_index, shape.features_field_index)?;
    let center_x_field = program.field_id(resolved.dex_file_index, shape.center_x_field_index)?;
    let center_y_field = program.field_id(resolved.dex_file_index, shape.center_y_field_index)?;
    let cubics_field = program.field_id(resolved.dex_file_index, shape.cubics_field_index)?;
    if features_field.class_descriptor != resolved.class_descriptor
        || center_x_field.class_descriptor != resolved.class_descriptor
        || center_y_field.class_descriptor != resolved.class_descriptor
        || cubics_field.class_descriptor != resolved.class_descriptor
        || features_field.type_descriptor != "Ljava/util/AbstractList;"
        || center_x_field.type_descriptor != "F"
        || center_y_field.type_descriptor != "F"
        || !cubics_field.type_descriptor.starts_with('L')
    {
        return Ok(None);
    }
    let feature_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.feature_type_index)?;
    let feature_cubics_field =
        program.field_id(resolved.dex_file_index, shape.feature_cubics_field_index)?;
    if feature_cubics_field.class_descriptor != feature_descriptor
        || feature_cubics_field.type_descriptor != "Ljava/util/List;"
    {
        return Ok(None);
    }
    let cubic_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.cubic_type_index)?;
    let cubic_points_field =
        program.field_id(resolved.dex_file_index, shape.cubic_points_field_index)?;
    if cubic_points_field.class_descriptor != cubic_descriptor
        || cubic_points_field.type_descriptor != "[F"
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_size_method_index,
        "Ljava/util/List;",
        "size",
        "()I",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_get_method_index,
        "Ljava/util/List;",
        "get",
        "(I)Ljava/lang/Object;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_anchor_x_method_index,
        &cubic_descriptor,
        "a",
        "()F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_anchor_y_method_index,
        &cubic_descriptor,
        "b",
        "()F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.cubic_zero_length_method_index,
        &cubic_descriptor,
        "f",
        "()Z",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.math_abs_method_index,
        "Ljava/lang/Math;",
        "abs",
        "(F)F",
    )? {
        return Ok(None);
    }
    let cubic_split = program.method_id(resolved.dex_file_index, shape.cubic_split_method_index)?;
    if cubic_split.class_descriptor != cubic_descriptor
        || cubic_split.proto.parameters != ["F".to_owned()]
        || !cubic_split.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let cubic_factory =
        program.method_id(resolved.dex_file_index, shape.cubic_factory_method_index)?;
    if cubic_factory.proto.parameters
        != [
            "F".to_owned(),
            "F".to_owned(),
            "F".to_owned(),
            "F".to_owned(),
            "F".to_owned(),
            "F".to_owned(),
            "F".to_owned(),
            "F".to_owned(),
        ]
        || cubic_factory.proto.return_type != cubic_descriptor
    {
        return Ok(None);
    }
    let Some(list_fields) = detect_object_array_append_fields_from_method_ref(
        program,
        resolved.dex_file_index,
        shape.list_add_method_index,
    )?
    else {
        return Ok(None);
    };
    let list_factory =
        program.method_id(resolved.dex_file_index, shape.list_factory_method_index)?;
    if !list_factory.proto.parameters.is_empty() || !list_factory.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let list_freeze = program.method_id(resolved.dex_file_index, shape.list_freeze_method_index)?;
    if list_freeze.proto.parameters.len() != 1
        || list_freeze.proto.parameters[0] != list_factory.proto.return_type
        || list_freeze.proto.return_type != list_factory.proto.return_type
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.builder_size_method_index,
        &list_factory.proto.return_type,
        "a",
        "()I",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.builder_get_method_index,
        &list_factory.proto.return_type,
        "get",
        "(I)Ljava/lang/Object;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.exception_constructor_method_index,
        "Ljava/lang/IllegalArgumentException;",
        "<init>",
        "(Ljava/lang/String;)V",
    )? {
        return Ok(None);
    }
    if program.string_value(resolved.dex_file_index, shape.contiguity_string_index)?
        != "RoundedPolygon must be contiguous, with the anchor points of all curves matching the anchor points of the preceding and succeeding cubics"
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::RoundedPolygonConstructor {
        receiver_arg: 0,
        features_arg: 1,
        center_x_arg: 2,
        center_y_arg: 3,
        features_field_index: shape.features_field_index,
        center_x_field_index: shape.center_x_field_index,
        center_y_field_index: shape.center_y_field_index,
        cubics_field_index: shape.cubics_field_index,
        feature_cubics_field_index: shape.feature_cubics_field_index,
        cubic_points_field_index: shape.cubic_points_field_index,
        list_freeze_method_index: shape.list_freeze_method_index,
        list_array_field_index: list_fields.array_field_index,
        list_size_field_index: list_fields.size_field_index,
        list_read_only_field_index: list_fields.read_only_field_index,
        list_mod_count_field_index: list_fields.mod_count_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct RoundedPolygonConstructorShape {
    pub(in crate::dex_run) features_string_index: u32,
    pub(in crate::dex_run) features_field_index: u32,
    pub(in crate::dex_run) center_x_field_index: u32,
    pub(in crate::dex_run) center_y_field_index: u32,
    pub(in crate::dex_run) cubics_field_index: u32,
    pub(in crate::dex_run) feature_type_index: u32,
    pub(in crate::dex_run) feature_cubics_field_index: u32,
    pub(in crate::dex_run) cubic_type_index: u32,
    pub(in crate::dex_run) cubic_split_method_index: u32,
    pub(in crate::dex_run) cubic_zero_length_method_index: u32,
    pub(in crate::dex_run) cubic_anchor_x_method_index: u32,
    pub(in crate::dex_run) cubic_anchor_y_method_index: u32,
    pub(in crate::dex_run) cubic_points_field_index: u32,
    pub(in crate::dex_run) cubic_factory_method_index: u32,
    pub(in crate::dex_run) list_factory_method_index: u32,
    pub(in crate::dex_run) list_size_method_index: u32,
    pub(in crate::dex_run) list_get_method_index: u32,
    pub(in crate::dex_run) list_add_method_index: u32,
    pub(in crate::dex_run) list_freeze_method_index: u32,
    pub(in crate::dex_run) builder_size_method_index: u32,
    pub(in crate::dex_run) builder_get_method_index: u32,
    pub(in crate::dex_run) math_abs_method_index: u32,
    pub(in crate::dex_run) contiguity_string_index: u32,
    pub(in crate::dex_run) exception_constructor_method_index: u32,
}

// cite: androidx RoundedPolygon.kt#RoundedPolygon, cubics
// cite: androidx Cubic.kt#zeroLength, split
pub(in crate::dex_run) fn detect_rounded_polygon_constructor_shape(
    code: &DexCodeItem,
) -> Option<RoundedPolygonConstructorShape> {
    let ins = &code.instructions;
    if code.registers_size != 22 || code.ins_size != 4 || code.outs_size != 8 || ins.len() != 357 {
        return None;
    }
    let fixed = [
        (4, 0x021a),
        (6, 0x2071),
        (9, 0x1070),
        (12, 0x015b),
        (16, 0x0259),
        (20, 0x0259),
        (22, 0x0071),
        (26, 0x1072),
        (37, 0x2072),
        (41, 0x031f),
        (43, 0x3354),
        (45, 0x1072),
        (51, 0x2072),
        (55, 0x031f),
        (57, 0x3354),
        (59, 0x2072),
        (63, 0x031f),
        (67, 0x206e),
        (73, 0x091f),
        (75, 0x3354),
        (77, 0x031f),
        (81, 0x2072),
        (85, 0x0b1f),
        (87, 0xbb54),
        (89, 0x2072),
        (97, 0x1071),
        (105, 0x2072),
        (109, 0x031f),
        (111, 0x3354),
        (113, 0x2072),
        (119, 0x1071),
        (126, 0x1072),
        (140, 0x0c54),
        (142, 0x1072),
        (157, 0x0c54),
        (159, 0x2072),
        (163, 0x0c1f),
        (165, 0xcc54),
        (167, 0x1072),
        (174, 0x2072),
        (178, 0x0f1f),
        (180, 0x106e),
        (188, 0x206e),
        (202, 0x106e),
        (208, 0xa454),
        (216, 0x106e),
        (246, 0x8354),
        (262, 0x1154),
        (268, 0x0877),
        (272, 0x206e),
        (275, 0x1071),
        (279, 0x015b),
        (281, 0x106e),
        (286, 0x206e),
        (290, 0x106e),
        (297, 0x0454),
        (299, 0x206e),
        (303, 0x041f),
        (305, 0x4554),
        (309, 0x021f),
        (311, 0x106e),
        (316, 0x1071),
        (327, 0x4554),
        (331, 0x106e),
        (336, 0x1071),
        (348, 0x0122),
        (350, 0x021a),
        (352, 0x2070),
        (356, 0x000e),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[27] != ins[46] || ins[27] != ins[127] || ins[27] != ins[143] || ins[27] != ins[168] {
        return None;
    }
    if ins[38] != ins[52]
        || ins[38] != ins[60]
        || ins[38] != ins[82]
        || ins[38] != ins[90]
        || ins[38] != ins[106]
        || ins[38] != ins[114]
        || ins[38] != ins[160]
        || ins[38] != ins[175]
    {
        return None;
    }
    if ins[42] != ins[56] || ins[42] != ins[86] || ins[42] != ins[110] || ins[42] != ins[164] {
        return None;
    }
    if ins[64] != ins[74]
        || ins[64] != ins[78]
        || ins[64] != ins[179]
        || ins[64] != ins[304]
        || ins[64] != ins[310]
    {
        return None;
    }
    if ins[13] != ins[141] || ins[13] != ins[158] {
        return None;
    }
    if ins[44] != ins[58] || ins[44] != ins[88] || ins[44] != ins[112] || ins[44] != ins[166] {
        return None;
    }
    if ins[189] != ins[273] {
        return None;
    }
    if ins[203] != ins[312] || ins[217] != ins[332] {
        return None;
    }
    if ins[209] != ins[247] || ins[209] != ins[263] || ins[209] != ins[306] || ins[209] != ins[328]
    {
        return None;
    }
    if ins[282] != ins[291] || ins[287] != ins[300] || ins[317] != ins[337] {
        return None;
    }

    Some(RoundedPolygonConstructorShape {
        features_string_index: u32::from(ins[5]),
        features_field_index: u32::from(ins[13]),
        center_x_field_index: u32::from(ins[17]),
        center_y_field_index: u32::from(ins[21]),
        cubics_field_index: u32::from(ins[280]),
        feature_type_index: u32::from(ins[42]),
        feature_cubics_field_index: u32::from(ins[44]),
        cubic_type_index: u32::from(ins[64]),
        cubic_split_method_index: u32::from(ins[68]),
        cubic_zero_length_method_index: u32::from(ins[181]),
        cubic_anchor_x_method_index: u32::from(ins[203]),
        cubic_anchor_y_method_index: u32::from(ins[217]),
        cubic_points_field_index: u32::from(ins[209]),
        cubic_factory_method_index: u32::from(ins[269]),
        list_factory_method_index: u32::from(ins[23]),
        list_size_method_index: u32::from(ins[27]),
        list_get_method_index: u32::from(ins[38]),
        list_add_method_index: u32::from(ins[189]),
        list_freeze_method_index: u32::from(ins[276]),
        builder_size_method_index: u32::from(ins[282]),
        builder_get_method_index: u32::from(ins[287]),
        math_abs_method_index: u32::from(ins[317]),
        contiguity_string_index: u32::from(ins[351]),
        exception_constructor_method_index: u32::from(ins[353]),
    })
}

pub(in crate::dex_run) fn detect_measured_polygon_measure_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_measured_polygon_measure_shape(code) else {
        return Ok(None);
    };
    let polygon_features_field =
        program.field_id(resolved.dex_file_index, shape.polygon_features_field_index)?;
    if polygon_features_field.class_descriptor != resolved.method.proto.parameters[1]
        || polygon_features_field.type_descriptor != "Ljava/util/AbstractList;"
    {
        return Ok(None);
    }
    let feature_cubics_field =
        program.field_id(resolved.dex_file_index, shape.feature_cubics_field_index)?;
    if feature_cubics_field.type_descriptor != "Ljava/util/List;" {
        return Ok(None);
    }
    let corner_descriptor =
        program.type_descriptor(resolved.dex_file_index, shape.corner_type_index)?;
    if !program.descriptor_matches_type(&corner_descriptor, &feature_cubics_field.class_descriptor)
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_size_method_index,
        "Ljava/util/List;",
        "size",
        "()I",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.list_get_method_index,
        "Ljava/util/List;",
        "get",
        "(I)Ljava/lang/Object;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.array_list_add_method_index,
        "Ljava/util/ArrayList;",
        "add",
        "(Ljava/lang/Object;)Z",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.array_list_size_method_index,
        "Ljava/util/ArrayList;",
        "size",
        "()I",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.array_list_get_method_index,
        "Ljava/util/ArrayList;",
        "get",
        "(I)Ljava/lang/Object;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.float_value_of_method_index,
        "Ljava/lang/Float;",
        "valueOf",
        "(F)Ljava/lang/Float;",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.number_float_value_method_index,
        "Ljava/lang/Number;",
        "floatValue",
        "()F",
    )? || !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.number_int_value_method_index,
        "Ljava/lang/Number;",
        "intValue",
        "()I",
    )? {
        return Ok(None);
    }

    let Some(list_fields) = detect_object_array_append_fields_from_method_ref(
        program,
        resolved.dex_file_index,
        shape.list_add_method_index,
    )?
    else {
        return Ok(None);
    };
    let list_factory =
        program.method_id(resolved.dex_file_index, shape.list_factory_method_index)?;
    if !list_factory.proto.parameters.is_empty() || !list_factory.proto.return_type.starts_with('L')
    {
        return Ok(None);
    }
    let list_freeze = program.method_id(resolved.dex_file_index, shape.list_freeze_method_index)?;
    if list_freeze.proto.parameters.len() != 1
        || list_freeze.proto.parameters[0] != list_factory.proto.return_type
        || list_freeze.proto.return_type != list_factory.proto.return_type
    {
        return Ok(None);
    }

    let measure_method =
        program.method_id(resolved.dex_file_index, shape.measure_cubic_method_index)?;
    if measure_method.class_descriptor != resolved.method.proto.parameters[0] {
        return Ok(None);
    }
    let Some(measure_shape) = method_ref_angular_measure_cubic_shape(
        program,
        resolved.dex_file_index,
        shape.measure_cubic_method_index,
    )?
    else {
        return Ok(None);
    };
    if measure_method.proto.parameters.len() != 1
        || measure_method.proto.parameters[0].as_str() != measure_shape.cubic_descriptor.as_str()
        || measure_method.proto.return_type != "F"
    {
        return Ok(None);
    }
    let Some(progress_fields) = method_ref_progress_feature_constructor_fields(
        program,
        resolved.dex_file_index,
        shape.progress_feature_constructor_method_index,
        &feature_cubics_field.class_descriptor,
    )?
    else {
        return Ok(None);
    };
    let Some(polygon_fields) = method_ref_measured_polygon_constructor_fields(
        program,
        resolved.dex_file_index,
        shape.measured_polygon_constructor_method_index,
        &resolved.method.proto.parameters[0],
        &measure_shape.cubic_descriptor,
    )?
    else {
        return Ok(None);
    };
    let constructor = program.method_id(
        resolved.dex_file_index,
        shape.measured_polygon_constructor_method_index,
    )?;
    if constructor.class_descriptor != resolved.method.proto.return_type {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::MeasuredPolygonMeasure {
        measurer_arg: 0,
        polygon_arg: 1,
        polygon_features_field_index: shape.polygon_features_field_index,
        feature_cubics_field_index: shape.feature_cubics_field_index,
        cubic_points_field_index: measure_shape.cubic_points_field_index,
        corner_type_index: shape.corner_type_index,
        center_x_field_index: measure_shape.center_x_field_index,
        center_y_field_index: measure_shape.center_y_field_index,
        measured_polygon_measurer_field_index: polygon_fields.measurer_field_index,
        measured_polygon_cubics_field_index: polygon_fields.cubics_field_index,
        measured_polygon_features_field_index: polygon_fields.features_field_index,
        measured_cubic_owner_field_index: polygon_fields.measured_cubic_fields.owner_field_index,
        measured_cubic_cubic_field_index: polygon_fields.measured_cubic_fields.cubic_field_index,
        measured_cubic_size_field_index: polygon_fields.measured_cubic_fields.size_field_index,
        measured_cubic_start_field_index: polygon_fields.measured_cubic_fields.start_field_index,
        measured_cubic_end_field_index: polygon_fields.measured_cubic_fields.end_field_index,
        progress_feature_progress_field_index: progress_fields.progress_field_index,
        progress_feature_feature_field_index: progress_fields.feature_field_index,
        list_freeze_method_index: shape.list_freeze_method_index,
        list_array_field_index: list_fields.array_field_index,
        list_size_field_index: list_fields.size_field_index,
        list_read_only_field_index: list_fields.read_only_field_index,
        list_mod_count_field_index: list_fields.mod_count_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct MeasuredPolygonMeasureShape {
    pub(in crate::dex_run) polygon_features_field_index: u32,
    pub(in crate::dex_run) feature_cubics_field_index: u32,
    pub(in crate::dex_run) corner_type_index: u32,
    pub(in crate::dex_run) measure_cubic_method_index: u32,
    pub(in crate::dex_run) list_size_method_index: u32,
    pub(in crate::dex_run) list_get_method_index: u32,
    pub(in crate::dex_run) array_list_add_method_index: u32,
    pub(in crate::dex_run) array_list_size_method_index: u32,
    pub(in crate::dex_run) array_list_get_method_index: u32,
    pub(in crate::dex_run) float_value_of_method_index: u32,
    pub(in crate::dex_run) number_float_value_method_index: u32,
    pub(in crate::dex_run) number_int_value_method_index: u32,
    pub(in crate::dex_run) list_factory_method_index: u32,
    pub(in crate::dex_run) list_add_method_index: u32,
    pub(in crate::dex_run) list_freeze_method_index: u32,
    pub(in crate::dex_run) progress_feature_constructor_method_index: u32,
    pub(in crate::dex_run) measured_polygon_constructor_method_index: u32,
}

// cite: androidx PolygonMeasure.kt#measurePolygon
pub(in crate::dex_run) fn detect_measured_polygon_measure_shape(
    code: &DexCodeItem,
) -> Option<MeasuredPolygonMeasureShape> {
    let ins = &code.instructions;
    if code.registers_size != 14 || code.ins_size != 2 || code.outs_size != 5 || ins.len() != 263 {
        return None;
    }
    let fixed = [
        (0, 0x0022),
        (2, 0x1070),
        (5, 0x0122),
        (7, 0x1070),
        (10, 0xdd54),
        (12, 0x1072),
        (21, 0x2072),
        (25, 0x061f),
        (27, 0x6754),
        (36, 0x6920),
        (38, 0x6a54),
        (42, 0x1072),
        (49, 0x106e),
        (57, 0x0b22),
        (59, 0x3070),
        (62, 0x206e),
        (65, 0x2072),
        (69, 0x206e),
        (79, 0x1071),
        (91, 0x1071),
        (96, 0x0622),
        (100, 0x2070),
        (103, 0x206e),
        (106, 0x106e),
        (110, 0x1072),
        (116, 0x1072),
        (120, 0x071f),
        (126, 0x206e),
        (135, 0x1071),
        (139, 0x206e),
        (152, 0x1071),
        (158, 0x106e),
        (162, 0x0422),
        (168, 0x2070),
        (178, 0x2072),
        (184, 0x106e),
        (189, 0x206e),
        (195, 0x0071),
        (199, 0x106e),
        (205, 0x206e),
        (211, 0x6654),
        (215, 0x106e),
        (219, 0x0722),
        (221, 0x206e),
        (227, 0x206e),
        (234, 0x206e),
        (240, 0x8854),
        (244, 0x3070),
        (247, 0x206e),
        (253, 0x1071),
        (257, 0x0122),
        (259, 0x5470),
        (262, 0x0111),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[1] != ins[6] || ins[3] != ins[8] {
        return None;
    }
    if ins[13] != ins[43] || ins[13] != ins[172] {
        return None;
    }
    if ins[22] != ins[66] || ins[22] != ins[179] {
        return None;
    }
    if ins[28] != ins[39] {
        return None;
    }
    if ins[50] != ins[200] {
        return None;
    }
    if ins[63] != ins[70] || ins[63] != ins[104] || ins[63] != ins[140] {
        return None;
    }
    if ins[80] != ins[136] {
        return None;
    }
    if ins[159] != ins[185] {
        return None;
    }
    if ins[206] != ins[235] {
        return None;
    }
    if ins[222] != ins[228] {
        return None;
    }

    Some(MeasuredPolygonMeasureShape {
        polygon_features_field_index: u32::from(ins[11]),
        feature_cubics_field_index: u32::from(ins[28]),
        corner_type_index: u32::from(ins[37]),
        measure_cubic_method_index: u32::from(ins[127]),
        list_size_method_index: u32::from(ins[13]),
        list_get_method_index: u32::from(ins[22]),
        array_list_add_method_index: u32::from(ins[63]),
        array_list_size_method_index: u32::from(ins[50]),
        array_list_get_method_index: u32::from(ins[206]),
        float_value_of_method_index: u32::from(ins[80]),
        number_float_value_method_index: u32::from(ins[159]),
        number_int_value_method_index: u32::from(ins[216]),
        list_factory_method_index: u32::from(ins[196]),
        list_add_method_index: u32::from(ins[248]),
        list_freeze_method_index: u32::from(ins[254]),
        progress_feature_constructor_method_index: u32::from(ins[245]),
        measured_polygon_constructor_method_index: u32::from(ins[260]),
    })
}

pub(in crate::dex_run) struct AngularMeasureCubicShape {
    pub(in crate::dex_run) cubic_descriptor: String,
    pub(in crate::dex_run) cubic_points_field_index: u32,
    pub(in crate::dex_run) center_x_field_index: u32,
    pub(in crate::dex_run) center_y_field_index: u32,
}

pub(in crate::dex_run) fn method_ref_angular_measure_cubic_shape(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
) -> Result<Option<AngularMeasureCubicShape>> {
    let method = program.method_id(dex_file_index, method_index)?;
    if method.proto.parameters.len() != 1 || method.proto.return_type != "F" {
        return Ok(None);
    }
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    let Some(shape) = detect_angular_measure_cubic_shape(&code) else {
        return Ok(None);
    };
    let cubic_points_field = program.field_id(dex_file_index, shape.cubic_points_field_index)?;
    if cubic_points_field.class_descriptor != method.proto.parameters[0]
        || cubic_points_field.type_descriptor != "[F"
        || !field_ref_type_matches(program, dex_file_index, shape.center_x_field_index, "F")?
        || !field_ref_type_matches(program, dex_file_index, shape.center_y_field_index, "F")?
    {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        dex_file_index,
        shape.anchor_x_method_index,
        &method.proto.parameters[0],
        "a",
        "()F",
    )? || !method_ref_matches(
        program,
        dex_file_index,
        shape.anchor_y_method_index,
        &method.proto.parameters[0],
        "b",
        "()F",
    )? || !method_ref_proto_matches(program, dex_file_index, shape.angle_method_index, "(FF)F")?
        || !method_ref_proto_matches(
            program,
            dex_file_index,
            shape.positive_modulo_method_index,
            "(FF)F",
        )?
    {
        return Ok(None);
    }

    Ok(Some(AngularMeasureCubicShape {
        cubic_descriptor: method.proto.parameters[0].clone(),
        cubic_points_field_index: shape.cubic_points_field_index,
        center_x_field_index: shape.center_x_field_index,
        center_y_field_index: shape.center_y_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct AngularMeasureCubicShapeFields {
    pub(in crate::dex_run) anchor_x_method_index: u32,
    pub(in crate::dex_run) anchor_y_method_index: u32,
    pub(in crate::dex_run) angle_method_index: u32,
    pub(in crate::dex_run) positive_modulo_method_index: u32,
    pub(in crate::dex_run) cubic_points_field_index: u32,
    pub(in crate::dex_run) center_x_field_index: u32,
    pub(in crate::dex_run) center_y_field_index: u32,
}

pub(in crate::dex_run) fn detect_angular_measure_cubic_shape(
    code: &DexCodeItem,
) -> Option<AngularMeasureCubicShapeFields> {
    let ins = &code.instructions;
    if code.registers_size != 6 || code.ins_size != 2 || code.outs_size != 2 || ins.len() != 55 {
        return None;
    }
    let fixed = [
        (0, 0x001a),
        (2, 0x2071),
        (5, 0x106e),
        (9, 0x4152),
        (12, 0x106e),
        (16, 0x4352),
        (19, 0x2071),
        (24, 0x5554),
        (33, 0x2071),
        (40, 0x2071),
        (53, 0x050f),
        (54, 0x000f),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[20] != ins[34] {
        return None;
    }

    Some(AngularMeasureCubicShapeFields {
        anchor_x_method_index: u32::from(ins[6]),
        anchor_y_method_index: u32::from(ins[13]),
        angle_method_index: u32::from(ins[20]),
        positive_modulo_method_index: u32::from(ins[41]),
        cubic_points_field_index: u32::from(ins[25]),
        center_x_field_index: u32::from(ins[10]),
        center_y_field_index: u32::from(ins[17]),
    })
}

pub(in crate::dex_run) struct ProgressFeatureConstructorFields {
    pub(in crate::dex_run) progress_field_index: u32,
    pub(in crate::dex_run) feature_field_index: u32,
}

pub(in crate::dex_run) fn method_ref_progress_feature_constructor_fields(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
    feature_descriptor: &str,
) -> Result<Option<ProgressFeatureConstructorFields>> {
    let method = program.method_id(dex_file_index, method_index)?;
    if method.name != "<init>"
        || method.proto.return_type != "V"
        || method.proto.parameters != ["F".to_owned(), feature_descriptor.to_owned()]
    {
        return Ok(None);
    }
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    let ins = &code.instructions;
    if code.registers_size != 4
        || code.ins_size != 3
        || code.outs_size != 2
        || ins.len() != 13
        || ins[2] != 0x2071
        || ins[5] != 0x1070
        || ins[8] != 0x1259
        || ins[10] != 0x135b
        || ins[12] != 0x000e
    {
        return Ok(None);
    }
    let progress_field = program.field_id(dex_file_index, u32::from(ins[9]))?;
    let feature_field = program.field_id(dex_file_index, u32::from(ins[11]))?;
    if progress_field.class_descriptor != method.class_descriptor
        || feature_field.class_descriptor != method.class_descriptor
        || progress_field.type_descriptor != "F"
        || feature_field.type_descriptor != feature_descriptor
    {
        return Ok(None);
    }

    Ok(Some(ProgressFeatureConstructorFields {
        progress_field_index: u32::from(ins[9]),
        feature_field_index: u32::from(ins[11]),
    }))
}

pub(in crate::dex_run) struct MeasuredPolygonConstructorFields {
    pub(in crate::dex_run) measurer_field_index: u32,
    pub(in crate::dex_run) cubics_field_index: u32,
    pub(in crate::dex_run) features_field_index: u32,
    pub(in crate::dex_run) measured_cubic_fields: MeasuredCubicConstructorFields,
}

pub(in crate::dex_run) fn method_ref_measured_polygon_constructor_fields(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
    measurer_descriptor: &str,
    cubic_descriptor: &str,
) -> Result<Option<MeasuredPolygonConstructorFields>> {
    let method = program.method_id(dex_file_index, method_index)?;
    if method.name != "<init>"
        || method.proto.return_type != "V"
        || method.proto.parameters.len() != 4
        || method.proto.parameters[0] != measurer_descriptor
        || method.proto.parameters[2] != "Ljava/util/ArrayList;"
    {
        return Ok(None);
    }
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    let ins = &code.instructions;
    if code.registers_size != 12
        || code.ins_size != 5
        || code.outs_size != 5
        || ins.len() != 163
        || ins[42] != 0x785b
        || ins[44] != 0x795b
        || ins[46] != 0x0822
        || ins[87] != 0x5470
        || ins[120] != 0x785b
    {
        return Ok(None);
    }
    let measurer_field = program.field_id(dex_file_index, u32::from(ins[43]))?;
    let features_field = program.field_id(dex_file_index, u32::from(ins[45]))?;
    let cubics_field = program.field_id(dex_file_index, u32::from(ins[121]))?;
    if measurer_field.class_descriptor != method.class_descriptor
        || features_field.class_descriptor != method.class_descriptor
        || cubics_field.class_descriptor != method.class_descriptor
        || measurer_field.type_descriptor != measurer_descriptor
        || features_field.type_descriptor != method.proto.parameters[1]
        || cubics_field.type_descriptor != "Ljava/util/ArrayList;"
    {
        return Ok(None);
    }
    let Some(measured_cubic_fields) = method_ref_measured_cubic_constructor_fields(
        program,
        dex_file_index,
        u32::from(ins[88]),
        &method.class_descriptor,
        cubic_descriptor,
    )?
    else {
        return Ok(None);
    };

    Ok(Some(MeasuredPolygonConstructorFields {
        measurer_field_index: u32::from(ins[43]),
        cubics_field_index: u32::from(ins[121]),
        features_field_index: u32::from(ins[45]),
        measured_cubic_fields,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct MeasuredCubicConstructorFields {
    pub(in crate::dex_run) owner_field_index: u32,
    pub(in crate::dex_run) cubic_field_index: u32,
    pub(in crate::dex_run) size_field_index: u32,
    pub(in crate::dex_run) start_field_index: u32,
    pub(in crate::dex_run) end_field_index: u32,
}

pub(in crate::dex_run) fn method_ref_measured_cubic_constructor_fields(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
    measured_polygon_descriptor: &str,
    cubic_descriptor: &str,
) -> Result<Option<MeasuredCubicConstructorFields>> {
    let method = program.method_id(dex_file_index, method_index)?;
    if method.name != "<init>"
        || method.proto.return_type != "V"
        || method.proto.parameters
            != [
                measured_polygon_descriptor.to_owned(),
                cubic_descriptor.to_owned(),
                "F".to_owned(),
                "F".to_owned(),
            ]
    {
        return Ok(None);
    }
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    let ins = &code.instructions;
    if code.registers_size != 6
        || code.ins_size != 5
        || code.outs_size != 2
        || ins.len() != 37
        || ins[0] != 0x1070
        || ins[5] != 0x2071
        || ins[8] != 0x125b
        || ins[10] != 0x135b
        || ins[16] != 0x2254
        || ins[18] != 0x206e
        || ins[22] != 0x1259
        || ins[24] != 0x1459
        || ins[26] != 0x1559
    {
        return Ok(None);
    }
    let owner_field = program.field_id(dex_file_index, u32::from(ins[9]))?;
    let cubic_field = program.field_id(dex_file_index, u32::from(ins[11]))?;
    let size_field = program.field_id(dex_file_index, u32::from(ins[23]))?;
    let start_field = program.field_id(dex_file_index, u32::from(ins[25]))?;
    let end_field = program.field_id(dex_file_index, u32::from(ins[27]))?;
    if owner_field.class_descriptor != method.class_descriptor
        || cubic_field.class_descriptor != method.class_descriptor
        || size_field.class_descriptor != method.class_descriptor
        || start_field.class_descriptor != method.class_descriptor
        || end_field.class_descriptor != method.class_descriptor
        || owner_field.type_descriptor != measured_polygon_descriptor
        || cubic_field.type_descriptor != cubic_descriptor
        || size_field.type_descriptor != "F"
        || start_field.type_descriptor != "F"
        || end_field.type_descriptor != "F"
    {
        return Ok(None);
    }

    Ok(Some(MeasuredCubicConstructorFields {
        owner_field_index: u32::from(ins[9]),
        cubic_field_index: u32::from(ins[11]),
        size_field_index: u32::from(ins[23]),
        start_field_index: u32::from(ins[25]),
        end_field_index: u32::from(ins[27]),
    }))
}

pub(in crate::dex_run) fn detect_measured_cubic_cut_intrinsic(
    program: &DexProgram,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Result<Option<MethodIntrinsic>> {
    let Some(shape) = detect_measured_cubic_cut_shape(code) else {
        return Ok(None);
    };
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.object_get_class_method_index,
        "Ljava/lang/Object;",
        "getClass",
        "()Ljava/lang/Class;",
    )? {
        return Ok(None);
    }
    if !method_ref_matches(
        program,
        resolved.dex_file_index,
        shape.coerce_method_index,
        "Landroidx/glance/appwidget/protobuf/a0;",
        "r",
        "(FFF)F",
    )? {
        return Ok(None);
    }
    if !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        shape.size_field_index,
        "F",
    )? || !field_ref_type_matches(
        program,
        resolved.dex_file_index,
        shape.start_field_index,
        "F",
    )? || !field_ref_type_matches(program, resolved.dex_file_index, shape.end_field_index, "F")?
        || !field_ref_type_matches(
            program,
            resolved.dex_file_index,
            shape.center_x_field_index,
            "F",
        )?
        || !field_ref_type_matches(
            program,
            resolved.dex_file_index,
            shape.center_y_field_index,
            "F",
        )?
        || !field_ref_type_matches(
            program,
            resolved.dex_file_index,
            shape.cubic_points_field_index,
            "[F",
        )?
    {
        return Ok(None);
    }

    let cubic_field = program.field_id(resolved.dex_file_index, shape.cubic_field_index)?;
    let owner_field = program.field_id(resolved.dex_file_index, shape.owner_field_index)?;
    let owner_center_field =
        program.field_id(resolved.dex_file_index, shape.owner_center_field_index)?;
    if !cubic_field.type_descriptor.starts_with('L')
        || !owner_field.type_descriptor.starts_with('L')
        || !owner_center_field.type_descriptor.starts_with('L')
    {
        return Ok(None);
    }
    let split_method = program.method_id(resolved.dex_file_index, shape.split_method_index)?;
    if split_method.class_descriptor != cubic_field.type_descriptor
        || !split_method.proto.descriptor_is("(F)LG4/k;")
    {
        return Ok(None);
    }
    if !method_ref_measured_cubic_constructor_matches(
        program,
        resolved.dex_file_index,
        shape.measured_constructor_method_index,
        &resolved.class_descriptor,
        &owner_field.type_descriptor,
        &cubic_field.type_descriptor,
    )? {
        return Ok(None);
    }

    let Some((pair_first_field_index, pair_second_field_index)) =
        method_ref_pair_constructor_fields(
            program,
            resolved.dex_file_index,
            shape.pair_constructor_method_index,
        )?
    else {
        return Ok(None);
    };
    let pair_first = program.field_id(resolved.dex_file_index, pair_first_field_index)?;
    let pair_second = program.field_id(resolved.dex_file_index, pair_second_field_index)?;
    if pair_first.class_descriptor != resolved.method.proto.return_type
        || pair_second.class_descriptor != resolved.method.proto.return_type
        || pair_first.type_descriptor != "Ljava/lang/Object;"
        || pair_second.type_descriptor != "Ljava/lang/Object;"
    {
        return Ok(None);
    }

    let angle_intrinsic =
        method_ref_intrinsic(program, resolved.dex_file_index, shape.angle_method_index)?;
    if !matches!(
        angle_intrinsic,
        Some(MethodIntrinsic::FloatAtan2Normalize { .. })
    ) {
        return Ok(None);
    }
    let path_delta_intrinsic = method_ref_intrinsic(
        program,
        resolved.dex_file_index,
        shape.path_delta_method_index,
    )?;
    let Some(MethodIntrinsic::PathAngleDelta {
        curve_array_field_index,
        anchor_x_field_index,
        anchor_y_field_index,
        ..
    }) = path_delta_intrinsic
    else {
        return Ok(None);
    };
    if curve_array_field_index != shape.cubic_points_field_index
        || anchor_x_field_index != shape.center_x_field_index
        || anchor_y_field_index != shape.center_y_field_index
    {
        return Ok(None);
    }

    Ok(Some(MethodIntrinsic::MeasuredCubicCut {
        receiver_arg: 0,
        progress_arg: 1,
        cubic_field_index: shape.cubic_field_index,
        size_field_index: shape.size_field_index,
        start_field_index: shape.start_field_index,
        end_field_index: shape.end_field_index,
        owner_field_index: shape.owner_field_index,
        owner_center_field_index: shape.owner_center_field_index,
        center_x_field_index: shape.center_x_field_index,
        center_y_field_index: shape.center_y_field_index,
        cubic_points_field_index: shape.cubic_points_field_index,
        pair_first_field_index,
        pair_second_field_index,
    }))
}

#[derive(Clone, Copy)]
pub(in crate::dex_run) struct MeasuredCubicCutShape {
    pub(in crate::dex_run) coerce_method_index: u32,
    pub(in crate::dex_run) object_get_class_method_index: u32,
    pub(in crate::dex_run) angle_method_index: u32,
    pub(in crate::dex_run) path_delta_method_index: u32,
    pub(in crate::dex_run) split_method_index: u32,
    pub(in crate::dex_run) measured_constructor_method_index: u32,
    pub(in crate::dex_run) pair_constructor_method_index: u32,
    pub(in crate::dex_run) cubic_field_index: u32,
    pub(in crate::dex_run) size_field_index: u32,
    pub(in crate::dex_run) start_field_index: u32,
    pub(in crate::dex_run) end_field_index: u32,
    pub(in crate::dex_run) owner_field_index: u32,
    pub(in crate::dex_run) owner_center_field_index: u32,
    pub(in crate::dex_run) center_x_field_index: u32,
    pub(in crate::dex_run) center_y_field_index: u32,
    pub(in crate::dex_run) cubic_points_field_index: u32,
}

pub(in crate::dex_run) fn detect_measured_cubic_cut_shape(
    code: &DexCodeItem,
) -> Option<MeasuredCubicCutShape> {
    let ins = &code.instructions;
    if code.registers_size != 13 || code.ins_size != 2 || code.outs_size != 5 || ins.len() != 148 {
        return None;
    }
    let fixed = [
        (0, 0xb052),
        (2, 0xb152),
        (4, 0x3071),
        (6, 0x010c),
        (7, 0x0c0a),
        (8, 0xb052),
        (10, 0xb152),
        (12, 0x10c7),
        (13, 0x01a7),
        (14, 0x010c),
        (15, 0x01c9),
        (16, 0xb054),
        (18, 0x0254),
        (20, 0xb352),
        (22, 0x31c8),
        (23, 0x106e),
        (25, 0x0002),
        (26, 0xb354),
        (28, 0x041a),
        (30, 0x2071),
        (32, 0x0043),
        (33, 0x3454),
        (35, 0x0512),
        (36, 0x0544),
        (37, 0x0504),
        (38, 0x2652),
        (40, 0x65c7),
        (41, 0x1612),
        (42, 0x0444),
        (43, 0x0604),
        (44, 0x2652),
        (46, 0x64c7),
        (47, 0x2071),
        (49, 0x0045),
        (50, 0x040a),
        (51, 0x0522),
        (53, 0x5170),
        (55, 0x4235),
        (56, 0x0115),
        (57, 0x3f80),
        (58, 0x0212),
        (59, 0x1401),
        (60, 0x2601),
        (61, 0x07a7),
        (62, 0x0604),
        (63, 0x0814),
        (64, 0xc5ac),
        (65, 0x3727),
        (66, 0x072d),
        (67, 0x0807),
        (68, 0x2812),
        (69, 0x073d),
        (70, 0x001c),
        (71, 0x8782),
        (72, 0x08a8),
        (73, 0x0607),
        (74, 0x48c6),
        (75, 0x3912),
        (76, 0x9982),
        (77, 0x98c9),
        (78, 0x47c8),
        (79, 0x67c6),
        (80, 0x97c9),
        (81, 0x206e),
        (83, 0x0085),
        (84, 0x090a),
        (85, 0x206e),
        (87, 0x0075),
        (88, 0x0a0a),
        (89, 0x092e),
        (90, 0x0a09),
        (91, 0x093b),
        (92, 0x0004),
        (93, 0x7401),
        (94, 0xdf28),
        (95, 0x8601),
        (96, 0xdd28),
        (97, 0x46c6),
        (98, 0x8482),
        (99, 0x46c9),
        (100, 0x022e),
        (101, 0x0602),
        (102, 0x023c),
        (103, 0x0026),
        (104, 0x012e),
        (105, 0x0106),
        (106, 0x013c),
        (107, 0x0022),
        (108, 0x206e),
        (110, 0x0063),
        (111, 0x010c),
        (112, 0x1254),
        (114, 0x021f),
        (116, 0x1154),
        (118, 0x011f),
        (120, 0x0322),
        (122, 0xb452),
        (124, 0x5c70),
        (126, 0x4203),
        (127, 0x0222),
        (129, 0xb452),
        (131, 0x5470),
        (133, 0xc102),
        (134, 0x0c22),
        (136, 0x3070),
        (138, 0x023c),
        (139, 0x0c11),
        (140, 0x0c22),
        (142, 0x001a),
        (144, 0x2070),
        (146, 0x000c),
        (147, 0x0c27),
    ];
    for (index, expected) in fixed {
        if ins[index] != expected {
            return None;
        }
    }
    if ins[1] != ins[11] || ins[1] != ins[123] {
        return None;
    }
    if ins[3] != ins[9] || ins[3] != ins[130] {
        return None;
    }
    if ins[125] != ins[132] {
        return None;
    }

    Some(MeasuredCubicCutShape {
        coerce_method_index: u32::from(ins[5]),
        object_get_class_method_index: u32::from(ins[24]),
        angle_method_index: u32::from(ins[48]),
        path_delta_method_index: u32::from(ins[82]),
        split_method_index: u32::from(ins[109]),
        measured_constructor_method_index: u32::from(ins[125]),
        pair_constructor_method_index: u32::from(ins[137]),
        cubic_field_index: u32::from(ins[27]),
        size_field_index: u32::from(ins[21]),
        start_field_index: u32::from(ins[1]),
        end_field_index: u32::from(ins[3]),
        owner_field_index: u32::from(ins[17]),
        owner_center_field_index: u32::from(ins[19]),
        center_x_field_index: u32::from(ins[39]),
        center_y_field_index: u32::from(ins[45]),
        cubic_points_field_index: u32::from(ins[34]),
    })
}

pub(in crate::dex_run) fn method_ref_measured_cubic_constructor_matches(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
    measured_class_descriptor: &str,
    owner_class_descriptor: &str,
    cubic_class_descriptor: &str,
) -> Result<bool> {
    let method = program.method_id(dex_file_index, method_index)?;
    Ok(method.class_descriptor == measured_class_descriptor
        && method.name == "<init>"
        && method.proto.return_type == "V"
        && method.proto.parameters
            == [
                owner_class_descriptor.to_owned(),
                cubic_class_descriptor.to_owned(),
                "F".to_owned(),
                "F".to_owned(),
            ])
}

pub(in crate::dex_run) fn method_ref_pair_constructor_fields(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
) -> Result<Option<(u32, u32)>> {
    let method = program.method_id(dex_file_index, method_index)?;
    if method.name != "<init>"
        || !method
            .proto
            .descriptor_is("(Ljava/lang/Object;Ljava/lang/Object;)V")
    {
        return Ok(None);
    }
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };
    let code = program.code_item(&resolved)?;
    let ins = &code.instructions;
    if code.registers_size != 3
        || code.ins_size != 3
        || code.outs_size != 1
        || ins.len() != 8
        || ins[0] != 0x1070
        || ins[3] != 0x015b
        || ins[5] != 0x025b
        || ins[7] != 0x000e
    {
        return Ok(None);
    }
    let first_field_index = u32::from(ins[4]);
    let second_field_index = u32::from(ins[6]);
    let first_field = program.field_id(dex_file_index, first_field_index)?;
    let second_field = program.field_id(dex_file_index, second_field_index)?;
    if first_field.class_descriptor != method.class_descriptor
        || second_field.class_descriptor != method.class_descriptor
        || first_field.type_descriptor != "Ljava/lang/Object;"
        || second_field.type_descriptor != "Ljava/lang/Object;"
    {
        return Ok(None);
    }

    Ok(Some((first_field_index, second_field_index)))
}

pub(in crate::dex_run) fn invoke_static_one_arg(
    program: &DexProgram,
    dex_file_index: usize,
    instructions: &[u16],
    pc: usize,
    class_descriptor: &str,
    name: &str,
    proto_descriptor: &str,
) -> Result<Option<u16>> {
    let Some(instruction) = instructions.get(pc).copied() else {
        return Ok(None);
    };
    if dex_opcode(instruction) != 0x71 || ((instruction >> 12) & 0x0f) != 1 {
        return Ok(None);
    }
    let Some(method_index) = instructions.get(pc + 1).copied().map(u32::from) else {
        return Ok(None);
    };
    let Some(register_word) = instructions.get(pc + 2).copied() else {
        return Ok(None);
    };
    if !method_ref_matches(
        program,
        dex_file_index,
        method_index,
        class_descriptor,
        name,
        proto_descriptor,
    )? {
        return Ok(None);
    }

    Ok(Some(register_word & 0x000f))
}

pub(in crate::dex_run) fn invoke_static_args(
    program: &DexProgram,
    dex_file_index: usize,
    instructions: &[u16],
    pc: usize,
    class_descriptor: &str,
    name: &str,
    proto_descriptor: &str,
) -> Result<Option<Vec<u16>>> {
    let Some(instruction) = instructions.get(pc).copied() else {
        return Ok(None);
    };
    if dex_opcode(instruction) != 0x71 {
        return Ok(None);
    }
    let argument_count = ((instruction >> 12) & 0x0f) as usize;
    let Some(method_index) = instructions.get(pc + 1).copied().map(u32::from) else {
        return Ok(None);
    };
    let Some(register_word) = instructions.get(pc + 2).copied() else {
        return Ok(None);
    };
    if !method_ref_matches(
        program,
        dex_file_index,
        method_index,
        class_descriptor,
        name,
        proto_descriptor,
    )? {
        return Ok(None);
    }

    let candidates = [
        register_word & 0x000f,
        (register_word >> 4) & 0x000f,
        (register_word >> 8) & 0x000f,
        (register_word >> 12) & 0x000f,
        (instruction >> 8) & 0x000f,
    ];

    Ok(Some(candidates.into_iter().take(argument_count).collect()))
}

pub(in crate::dex_run) fn invoke_35c_args_matching_proto(
    program: &DexProgram,
    dex_file_index: usize,
    instructions: &[u16],
    pc: usize,
    opcode: u8,
    proto_descriptor: &str,
) -> Result<Option<Vec<u16>>> {
    let Some(instruction) = instructions.get(pc).copied() else {
        return Ok(None);
    };
    if dex_opcode(instruction) != opcode {
        return Ok(None);
    }
    let argument_count = ((instruction >> 12) & 0x0f) as usize;
    let Some(method_index) = instructions.get(pc + 1).copied().map(u32::from) else {
        return Ok(None);
    };
    let Some(register_word) = instructions.get(pc + 2).copied() else {
        return Ok(None);
    };
    if !method_ref_proto_matches(program, dex_file_index, method_index, proto_descriptor)? {
        return Ok(None);
    }

    let candidates = [
        register_word & 0x000f,
        (register_word >> 4) & 0x000f,
        (register_word >> 8) & 0x000f,
        (register_word >> 12) & 0x000f,
        (instruction >> 8) & 0x000f,
    ];

    Ok(Some(candidates.into_iter().take(argument_count).collect()))
}

pub(in crate::dex_run) fn method_ref_matches(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
    class_descriptor: &str,
    name: &str,
    proto_descriptor: &str,
) -> Result<bool> {
    let method = program.method_id(dex_file_index, method_index)?;
    Ok(method.class_descriptor == class_descriptor
        && method.name == name
        && method.proto.descriptor_is(proto_descriptor))
}

pub(in crate::dex_run) fn method_ref_proto_matches(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
    proto_descriptor: &str,
) -> Result<bool> {
    let method = program.method_id(dex_file_index, method_index)?;
    Ok(method.proto.descriptor_is(proto_descriptor))
}

pub(in crate::dex_run) fn field_ref_type_matches(
    program: &DexProgram,
    dex_file_index: usize,
    field_index: u32,
    type_descriptor: &str,
) -> Result<bool> {
    let field = program.field_id(dex_file_index, field_index)?;
    Ok(field.type_descriptor == type_descriptor)
}

pub(in crate::dex_run) fn method_ref_intrinsic(
    program: &DexProgram,
    dex_file_index: usize,
    method_index: u32,
) -> Result<Option<MethodIntrinsic>> {
    let method = program.method_id(dex_file_index, method_index)?;
    let Some(resolved) = program.resolve_exact_method(&method)? else {
        return Ok(None);
    };

    program.method_intrinsic(&resolved)
}

pub(in crate::dex_run) fn pack_float_pair(high: f32, low: f32) -> i64 {
    let high = i64::from(high.to_bits() as i32).wrapping_shl(32);
    let low = i64::from(low.to_bits() as i32) & 0xffff_ffff;
    high | low
}

pub(in crate::dex_run) fn coerce_float_in(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

pub(in crate::dex_run) fn graphics_vector_angle(x: f32, y: f32) -> f32 {
    let angle = (f64::from(y)).atan2(f64::from(x)) as f32;
    (angle + GRAPHICS_TWO_PI) % GRAPHICS_TWO_PI
}

pub(in crate::dex_run) fn graphics_positive_remainder(value: f32, modulus: f32) -> f32 {
    ((value % modulus) + modulus) % modulus
}

pub(in crate::dex_run) fn measured_cubic_size(
    values: &[f32; 8],
    center_x: f32,
    center_y: f32,
) -> f32 {
    let end_angle = graphics_vector_angle(values[6] - center_x, values[7] - center_y);
    let start_angle = graphics_vector_angle(values[0] - center_x, values[1] - center_y);
    let delta = graphics_positive_remainder(end_angle - start_angle, GRAPHICS_TWO_PI);
    if delta > GRAPHICS_TWO_PI - 0.0001 {
        0.0
    } else {
        delta
    }
}

pub(in crate::dex_run) fn measured_cubic_cut_t(
    values: &[f32; 8],
    center_x: f32,
    center_y: f32,
    start_angle: f32,
    target: f32,
) -> f32 {
    let mut upper = 1.0;
    let mut lower = 0.0;
    while upper - lower > 0.00001 {
        let left = ((2.0 * lower) + upper) / 3.0;
        let right = ((2.0 * upper) + lower) / 3.0;
        if measured_cubic_cut_error(values, center_x, center_y, start_angle, target, left)
            < measured_cubic_cut_error(values, center_x, center_y, start_angle, target, right)
        {
            upper = right;
        } else {
            lower = left;
        }
    }

    (lower + upper) / 2.0
}

pub(in crate::dex_run) fn measured_cubic_cut_error(
    values: &[f32; 8],
    center_x: f32,
    center_y: f32,
    start_angle: f32,
    target: f32,
    t: f32,
) -> f32 {
    let (x, y) = cubic_point(values, t);
    let angle = graphics_vector_angle(x - center_x, y - center_y);
    let delta = graphics_positive_remainder(angle - start_angle, GRAPHICS_TWO_PI);
    (delta - target).abs()
}

pub(in crate::dex_run) fn cubic_point(values: &[f32; 8], t: f32) -> (f32, f32) {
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

    (x, y)
}

pub(in crate::dex_run) fn split_cubic_values(values: &[f32; 8], t: f32) -> ([f32; 8], [f32; 8]) {
    let inverse = 1.0 - t;
    let (point_x, point_y) = cubic_point(values, t);
    let inverse_squared = inverse * inverse;
    let double_inverse_t = 2.0 * inverse * t;
    let t_squared = t * t;
    let left = [
        values[0],
        values[1],
        (values[2] * t) + (values[0] * inverse),
        (values[3] * t) + (values[1] * inverse),
        (values[4] * t_squared) + (values[2] * double_inverse_t) + (values[0] * inverse_squared),
        (values[5] * t_squared) + (values[3] * double_inverse_t) + (values[1] * inverse_squared),
        point_x,
        point_y,
    ];
    let right = [
        point_x,
        point_y,
        (values[6] * t_squared) + (values[4] * double_inverse_t) + (values[2] * inverse_squared),
        (values[7] * t_squared) + (values[5] * double_inverse_t) + (values[3] * inverse_squared),
        (values[6] * t) + (values[4] * inverse),
        (values[7] * t) + (values[5] * inverse),
        values[6],
        values[7],
    ];

    (left, right)
}

pub(in crate::dex_run) fn rounded_polygon_cubic_zero_length(values: &[f32; 8]) -> bool {
    (values[0] - values[6]).abs() < GRAPHICS_DISTANCE_EPSILON
        && (values[1] - values[7]).abs() < GRAPHICS_DISTANCE_EPSILON
}

pub(in crate::dex_run) fn rounded_polygon_cubic_approximate_bounds(values: &[f32; 8]) -> [f32; 4] {
    if rounded_polygon_cubic_zero_length(values) {
        return [values[0], values[1], values[0], values[1]];
    }
    [
        intrinsic_math_min_float(
            intrinsic_math_min_float(values[0], values[6]),
            intrinsic_math_min_float(values[2], values[4]),
        ),
        intrinsic_math_min_float(
            intrinsic_math_min_float(values[1], values[7]),
            intrinsic_math_min_float(values[3], values[5]),
        ),
        intrinsic_math_max_float(
            intrinsic_math_max_float(values[0], values[6]),
            intrinsic_math_max_float(values[2], values[4]),
        ),
        intrinsic_math_max_float(
            intrinsic_math_max_float(values[1], values[7]),
            intrinsic_math_max_float(values[3], values[5]),
        ),
    ]
}

pub(in crate::dex_run) fn intrinsic_math_min_float(left: f32, right: f32) -> f32 {
    if left.is_nan() || right.is_nan() {
        return f32::NAN;
    }
    if left == right {
        if left == 0.0 && (left.is_sign_negative() || right.is_sign_negative()) {
            return -0.0;
        }
        return left;
    }
    if left < right {
        left
    } else {
        right
    }
}

pub(in crate::dex_run) fn intrinsic_math_max_float(left: f32, right: f32) -> f32 {
    if left.is_nan() || right.is_nan() {
        return f32::NAN;
    }
    if left == right {
        if left == 0.0 && (left.is_sign_positive() || right.is_sign_positive()) {
            return 0.0;
        }
        return left;
    }
    if left > right {
        left
    } else {
        right
    }
}

pub(in crate::dex_run) fn rounded_polygon_cubics_are_contiguous(
    cubics: &[IntrinsicCubicObject],
) -> bool {
    let Some(mut previous) = cubics.last() else {
        return false;
    };
    for cubic in cubics {
        if (cubic.values[0] - previous.values[6]).abs() > GRAPHICS_DISTANCE_EPSILON
            || (cubic.values[1] - previous.values[7]).abs() > GRAPHICS_DISTANCE_EPSILON
        {
            return false;
        }
        previous = cubic;
    }

    true
}

const GRAPHICS_TWO_PI: f32 = 6.2831855;
const GRAPHICS_DISTANCE_EPSILON: f32 = 0.0001;

pub(in crate::dex_run) fn intrinsic_value_matches_field_descriptor(
    type_descriptor: &str,
    value: &DexValue,
) -> bool {
    match type_descriptor {
        "Z" | "B" | "C" | "S" | "I" => matches!(value, DexValue::Int(_)),
        "J" => matches!(value, DexValue::Long(_)),
        "F" => matches!(value, DexValue::Float(_)),
        _ if type_descriptor.starts_with('L') || type_descriptor.starts_with('[') => matches!(
            value,
            DexValue::Null | DexValue::String(_) | DexValue::Object(_) | DexValue::Reference(_)
        ),
        _ => false,
    }
}

pub(in crate::dex_run) fn intrinsic_value_matches_type(
    value_type: IntrinsicFieldValueType,
    value: &DexValue,
) -> bool {
    match (value_type, value) {
        (IntrinsicFieldValueType::Int, DexValue::Int(_))
        | (IntrinsicFieldValueType::Long, DexValue::Long(_))
        | (IntrinsicFieldValueType::Float, DexValue::Float(_))
        | (IntrinsicFieldValueType::Object, DexValue::Null)
        | (IntrinsicFieldValueType::Object, DexValue::String(_))
        | (IntrinsicFieldValueType::Object, DexValue::Object(_))
        | (IntrinsicFieldValueType::Object, DexValue::Reference(_)) => true,
        _ => false,
    }
}

pub(in crate::dex_run) fn read_long_argument(value: &DexValue) -> Option<i64> {
    match value {
        DexValue::Long(value) => Some(*value),
        _ => None,
    }
}

pub(in crate::dex_run) fn read_int_argument(value: &DexValue) -> Option<i32> {
    match value {
        DexValue::Int(value) => Some(*value),
        _ => None,
    }
}

pub(in crate::dex_run) fn parameter_word_index(code: &DexCodeItem, register: u16) -> Option<usize> {
    let first_parameter = code.registers_size.checked_sub(code.ins_size)?;
    if register < first_parameter {
        return None;
    }
    let index = register - first_parameter;
    if index >= code.ins_size {
        return None;
    }
    Some(index as usize)
}

pub(in crate::dex_run) fn dex_opcode(instruction: u16) -> u8 {
    (instruction & 0x00ff) as u8
}

pub(in crate::dex_run) fn dex_high_byte(instruction: u16) -> u16 {
    instruction >> 8
}

pub(in crate::dex_run) fn dex_nibble_a(instruction: u16) -> u16 {
    (instruction >> 8) & 0x000f
}

pub(in crate::dex_run) fn dex_nibble_b(instruction: u16) -> u16 {
    (instruction >> 12) & 0x000f
}

pub(in crate::dex_run) fn dex_12x(instruction: u16, opcode: u8) -> Option<(u16, u16)> {
    if dex_opcode(instruction) != opcode {
        return None;
    }

    Some((dex_nibble_a(instruction), dex_nibble_b(instruction)))
}

pub(in crate::dex_run) fn dex_23x(
    instruction: u16,
    next: u16,
    opcode: u8,
) -> Option<(u16, u16, u16)> {
    if dex_opcode(instruction) != opcode {
        return None;
    }

    Some((
        dex_high_byte(instruction),
        next & 0x00ff,
        (next >> 8) & 0x00ff,
    ))
}

pub(in crate::dex_run) fn dex_22b(
    instruction: u16,
    next: u16,
    opcode: u8,
) -> Option<(u16, u16, i8)> {
    if dex_opcode(instruction) != opcode {
        return None;
    }

    Some((dex_high_byte(instruction), next & 0x00ff, (next >> 8) as i8))
}

pub(in crate::dex_run) fn sign_extend_dex_nibble(value: u16) -> i32 {
    let value = value as i32;
    if value & 0x08 == 0 {
        value
    } else {
        value | !0x0f
    }
}
