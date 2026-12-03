use crate::dex::{DexFieldId, DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Checkable.java#Checkable, setChecked, isChecked, toggle
// cite: frameworks-base CompoundButton.java#CompoundButton, isChecked, setChecked, toggle, setOnCheckedChangeListener, OnCheckedChangeListener, setStateDescription
// cite: frameworks-base CheckBox.java#CheckBox
// cite: frameworks-base RadioButton.java#RadioButton
// cite: frameworks-base RadioGroup.java#RadioGroup, setOnCheckedChangeListener, OnCheckedChangeListener, getCheckedRadioButtonId, check, clearCheck
// cite: frameworks-base ProgressBar.java#ProgressBar, getProgress, setProgress, getMax, setMax
// cite: frameworks-base AbsSeekBar.java#AbsSeekBar
// cite: frameworks-base SeekBar.java#SeekBar, setOnSeekBarChangeListener, OnSeekBarChangeListener
// cite: frameworks-base AbsSpinner.java#AbsSpinner, setAdapter, setSelection
// cite: frameworks-base Spinner.java#Spinner, setAdapter
// cite: frameworks-base ArrayAdapter.java#ArrayAdapter, setDropDownViewResource, getCount, getItem, getItemId
// cite: frameworks-base Toast.java#Toast, makeText, show, cancel, LENGTH_SHORT, LENGTH_LONG
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Checkable;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "setChecked",
                proto: "(Z)V",
                handler: compound_set_checked,
            },
            MethodSpec {
                name: "isChecked",
                proto: "()Z",
                handler: compound_is_checked,
            },
            MethodSpec {
                name: "toggle",
                proto: "()V",
                handler: compound_toggle,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/CompoundButton$OnCheckedChangeListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/CompoundButton;",
        superclass: Some("Landroid/widget/Button;"),
        interfaces: &["Landroid/widget/Checkable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "isChecked",
                proto: "()Z",
                handler: compound_is_checked,
            },
            MethodSpec {
                name: "setChecked",
                proto: "(Z)V",
                handler: compound_set_checked,
            },
            MethodSpec {
                name: "toggle",
                proto: "()V",
                handler: compound_toggle,
            },
            MethodSpec {
                name: "setOnCheckedChangeListener",
                proto: "(Landroid/widget/CompoundButton$OnCheckedChangeListener;)V",
                handler: compound_set_listener,
            },
            MethodSpec {
                name: "setStateDescription",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/CheckBox;",
        superclass: Some("Landroid/widget/CompoundButton;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/RadioButton;",
        superclass: Some("Landroid/widget/CompoundButton;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/RadioGroup$OnCheckedChangeListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/RadioGroup;",
        superclass: Some("Landroid/widget/LinearLayout;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setOnCheckedChangeListener",
                proto: "(Landroid/widget/RadioGroup$OnCheckedChangeListener;)V",
                handler: radio_group_set_listener,
            },
            MethodSpec {
                name: "getCheckedRadioButtonId",
                proto: "()I",
                handler: radio_group_get_checked_id,
            },
            MethodSpec {
                name: "check",
                proto: "(I)V",
                handler: radio_group_check,
            },
            MethodSpec {
                name: "clearCheck",
                proto: "()V",
                handler: radio_group_clear_check,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/ProgressBar;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getProgress",
                proto: "()I",
                handler: progress_bar_get_progress,
            },
            MethodSpec {
                name: "setProgress",
                proto: "(I)V",
                handler: progress_bar_set_progress,
            },
            MethodSpec {
                name: "getMax",
                proto: "()I",
                handler: progress_bar_get_max,
            },
            MethodSpec {
                name: "setMax",
                proto: "(I)V",
                handler: progress_bar_set_max,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/AbsSeekBar;",
        superclass: Some("Landroid/widget/ProgressBar;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/SeekBar$OnSeekBarChangeListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/SeekBar;",
        superclass: Some("Landroid/widget/AbsSeekBar;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setOnSeekBarChangeListener",
                proto: "(Landroid/widget/SeekBar$OnSeekBarChangeListener;)V",
                handler: seek_bar_set_listener,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/AbsSpinner;",
        superclass: Some("Landroid/widget/AdapterView;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setAdapter",
                proto: "(Landroid/widget/SpinnerAdapter;)V",
                handler: spinner_set_adapter,
            },
            MethodSpec {
                name: "setSelection",
                proto: "(I)V",
                handler: spinner_set_selection,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Spinner;",
        superclass: Some("Landroid/widget/AbsSpinner;"),
        interfaces: &["Landroid/content/DialogInterface$OnClickListener;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setAdapter",
                proto: "(Landroid/widget/SpinnerAdapter;)V",
                handler: spinner_set_adapter,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/ArrayAdapter;",
        superclass: Some("Landroid/widget/BaseAdapter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;I)V",
                handler: array_adapter_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;I[Ljava/lang/Object;)V",
                handler: array_adapter_init_array,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;ILjava/util/List;)V",
                handler: array_adapter_init_list,
            },
            MethodSpec {
                name: "setDropDownViewResource",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getCount",
                proto: "()I",
                handler: array_adapter_get_count,
            },
            MethodSpec {
                name: "getItem",
                proto: "(I)Ljava/lang/Object;",
                handler: array_adapter_get_item,
            },
            MethodSpec {
                name: "getItemId",
                proto: "(I)J",
                handler: array_adapter_get_item_id,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Toast;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "LENGTH_SHORT",
                type_descriptor: "I",
                value: StaticFieldValue::Int(0),
            },
            StaticFieldSpec {
                name: "LENGTH_LONG",
                type_descriptor: "I",
                value: StaticFieldValue::Int(1),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "makeText",
                proto: "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
                handler: toast_make_text,
            },
            MethodSpec {
                name: "makeText",
                proto: "(Landroid/content/Context;II)Landroid/widget/Toast;",
                handler: toast_make_text,
            },
            MethodSpec {
                name: "show",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancel",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn compound_checked_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/CompoundButton;".to_owned(),
        type_descriptor: "Z".to_owned(),
        name: "mChecked".to_owned(),
    }
}

fn compound_listener_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/CompoundButton;".to_owned(),
        type_descriptor: "Landroid/widget/CompoundButton$OnCheckedChangeListener;".to_owned(),
        name: "mOnCheckedChangeListener".to_owned(),
    }
}

fn compound_is_checked(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let checked = match call
        .vm()
        .read_stored_instance_field(receiver, &compound_checked_field())
    {
        Some(DexValue::Int(value)) if value != 0 => 1,
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Int(checked)))
}

fn compound_set_checked(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let receiver = args[0].clone();
    let DexValue::Int(checked_raw) = args[1] else {
        return Ok(None);
    };
    let checked = if checked_raw != 0 { 1 } else { 0 };
    let previous = match call
        .vm()
        .read_stored_instance_field(&receiver, &compound_checked_field())
    {
        Some(DexValue::Int(value)) if value != 0 => 1,
        _ => 0,
    };
    call.vm().write_stored_instance_field(
        &receiver,
        &compound_checked_field(),
        DexValue::Int(checked),
    );
    if previous != checked {
        if let Some(listener) = call
            .vm()
            .read_stored_instance_field(&receiver, &compound_listener_field())
        {
            if let Some(class_descriptor) = call.value_class_descriptor(&listener) {
                let method = DexMethodId {
                    class_descriptor: class_descriptor.to_owned(),
                    name: "onCheckedChanged".to_owned(),
                    proto: DexProto {
                        shorty: "VLZ".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: vec![
                            "Landroid/widget/CompoundButton;".to_owned(),
                            "Z".to_owned(),
                        ],
                    },
                };
                if let Some(resolved) = call
                    .vm()
                    .resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
                {
                    let depth = call.depth();
                    let _ = call.vm().execute_method(
                        None,
                        &resolved,
                        Some(&[listener, receiver, DexValue::Int(checked)]),
                        depth + 1,
                    )?;
                }
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn compound_toggle(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first().cloned() else {
        return Ok(None);
    };
    let current = match call
        .vm()
        .read_stored_instance_field(&receiver, &compound_checked_field())
    {
        Some(DexValue::Int(value)) if value != 0 => 1,
        _ => 0,
    };
    let toggled = if current == 0 { 1 } else { 0 };
    call.vm().write_stored_instance_field(
        &receiver,
        &compound_checked_field(),
        DexValue::Int(toggled),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn compound_set_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    call.vm()
        .write_stored_instance_field(&args[0], &compound_listener_field(), args[1].clone());
    Ok(Some(DexExecutionResult::Void))
}

fn radio_group_checked_id_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/RadioGroup;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mCheckedId".to_owned(),
    }
}

fn radio_group_listener_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/RadioGroup;".to_owned(),
        type_descriptor: "Landroid/widget/RadioGroup$OnCheckedChangeListener;".to_owned(),
        name: "mOnCheckedChangeListener".to_owned(),
    }
}

fn radio_group_set_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    call.vm()
        .write_stored_instance_field(&args[0], &radio_group_listener_field(), args[1].clone());
    Ok(Some(DexExecutionResult::Void))
}

fn radio_group_get_checked_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let checked_id = match call
        .vm()
        .read_stored_instance_field(receiver, &radio_group_checked_id_field())
    {
        Some(DexValue::Int(id)) => id,
        _ => -1,
    };
    Ok(Some(DexExecutionResult::Int(checked_id)))
}

fn radio_group_check(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(id) = args[1] else {
        return Ok(None);
    };
    call.vm().write_stored_instance_field(
        &args[0],
        &radio_group_checked_id_field(),
        DexValue::Int(id),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn radio_group_clear_check(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    call.vm().write_stored_instance_field(
        receiver,
        &radio_group_checked_id_field(),
        DexValue::Int(-1),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn progress_bar_progress_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/ProgressBar;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mProgress".to_owned(),
    }
}

fn progress_bar_max_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/ProgressBar;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mMax".to_owned(),
    }
}

fn progress_bar_get_progress(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let progress = match call
        .vm()
        .read_stored_instance_field(receiver, &progress_bar_progress_field())
    {
        Some(DexValue::Int(value)) => value,
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Int(progress)))
}

fn progress_bar_set_progress(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(progress) = args[1] else {
        return Ok(None);
    };
    call.vm().write_stored_instance_field(
        &args[0],
        &progress_bar_progress_field(),
        DexValue::Int(progress),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn progress_bar_get_max(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let max = match call
        .vm()
        .read_stored_instance_field(receiver, &progress_bar_max_field())
    {
        Some(DexValue::Int(value)) => value,
        _ => 100,
    };
    Ok(Some(DexExecutionResult::Int(max)))
}

fn progress_bar_set_max(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(max) = args[1] else {
        return Ok(None);
    };
    call.vm()
        .write_stored_instance_field(&args[0], &progress_bar_max_field(), DexValue::Int(max));
    Ok(Some(DexExecutionResult::Void))
}

fn seek_bar_listener_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/SeekBar;".to_owned(),
        type_descriptor: "Landroid/widget/SeekBar$OnSeekBarChangeListener;".to_owned(),
        name: "mOnSeekBarChangeListener".to_owned(),
    }
}

fn seek_bar_set_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    call.vm()
        .write_stored_instance_field(&args[0], &seek_bar_listener_field(), args[1].clone());
    Ok(Some(DexExecutionResult::Void))
}

fn spinner_set_adapter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_view_adapter(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn spinner_set_selection(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_view_selected_position(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn array_adapter_items_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/ArrayAdapter;".to_owned(),
        type_descriptor: "[Ljava/lang/Object;".to_owned(),
        name: "mObjects".to_owned(),
    }
}

fn array_adapter_init(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn array_adapter_init_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    call.vm()
        .write_stored_instance_field(&args[0], &array_adapter_items_field(), args[3].clone());
    Ok(Some(DexExecutionResult::Void))
}

fn array_adapter_init_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    call.vm()
        .write_stored_instance_field(&args[0], &array_adapter_items_field(), args[3].clone());
    Ok(Some(DexExecutionResult::Void))
}

fn array_adapter_get_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let count = match call
        .vm()
        .read_stored_instance_field(receiver, &array_adapter_items_field())
    {
        Some(value) => call.vm().array_len(&value).unwrap_or(0) as i32,
        None => 0,
    };
    Ok(Some(DexExecutionResult::Int(count)))
}

fn array_adapter_get_item(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(index) = args[1] else {
        return Ok(None);
    };
    let item = call
        .vm()
        .read_stored_instance_field(&args[0], &array_adapter_items_field())
        .and_then(|value| {
            usize::try_from(index)
                .ok()
                .and_then(|idx| call.vm().array_get(&value, idx))
        })
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(item)))
}

fn array_adapter_get_item_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(index) = args[1] else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(i64::from(
        index,
    )))))
}

fn toast_make_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm()
            .allocate_object("Landroid/widget/Toast;".to_owned()),
    )))
}
