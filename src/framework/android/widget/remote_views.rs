use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::RemoteViewAction;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base RemoteViews.java#RemoteViews, getPackage, getLayoutId, addAction, setTextViewText, setChronometer, setImageViewResource, setImageViewBitmap, setOnClickPendingIntent, setViewVisibility, setTextColor, setContentDescription, setInt, setBoolean, setString, setCharSequence
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/widget/RemoteViews;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/os/Parcelable;"],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;I)V",
            handler: remote_views_init,
        },
        MethodSpec {
            name: "getPackage",
            proto: "()Ljava/lang/String;",
            handler: remote_views_get_package,
        },
        MethodSpec {
            name: "getLayoutId",
            proto: "()I",
            handler: remote_views_get_layout_id,
        },
        MethodSpec {
            name: "setTextViewText",
            proto: "(ILjava/lang/CharSequence;)V",
            handler: remote_views_set_text_view_text,
        },
        MethodSpec {
            name: "setChronometer",
            proto: "(IJLjava/lang/String;Z)V",
            handler: remote_views_set_chronometer,
        },
        MethodSpec {
            name: "setImageViewResource",
            proto: "(II)V",
            handler: remote_views_set_image_view_resource,
        },
        MethodSpec {
            name: "setImageViewBitmap",
            proto: "(ILandroid/graphics/Bitmap;)V",
            handler: remote_views_set_image_view_bitmap,
        },
        MethodSpec {
            name: "setOnClickPendingIntent",
            proto: "(ILandroid/app/PendingIntent;)V",
            handler: remote_views_set_on_click_pending_intent,
        },
        MethodSpec {
            name: "setViewVisibility",
            proto: "(II)V",
            handler: remote_views_set_view_visibility,
        },
        MethodSpec {
            name: "setTextColor",
            proto: "(II)V",
            handler: remote_views_set_text_color,
        },
        MethodSpec {
            name: "setContentDescription",
            proto: "(ILjava/lang/CharSequence;)V",
            handler: remote_views_set_content_description,
        },
        MethodSpec {
            name: "setInt",
            proto: "(ILjava/lang/String;I)V",
            handler: remote_views_set_int,
        },
        MethodSpec {
            name: "setBoolean",
            proto: "(ILjava/lang/String;Z)V",
            handler: remote_views_set_boolean,
        },
        MethodSpec {
            name: "setString",
            proto: "(ILjava/lang/String;Ljava/lang/String;)V",
            handler: remote_views_set_string,
        },
        MethodSpec {
            name: "setCharSequence",
            proto: "(ILjava/lang/String;Ljava/lang/CharSequence;)V",
            handler: remote_views_set_char_sequence,
        },
    ],
}];

fn remote_views_field(name: &str, type_descriptor: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/widget/RemoteViews;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}

fn push_action(call: &FrameworkCall<'_>, receiver: &DexValue, action: RemoteViewAction) {
    let key = call.value_identity_key(receiver);
    call.app_mut()
        .remote_views_actions
        .entry(key)
        .or_default()
        .push(action);
}

fn remote_views_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, package_name, DexValue::Int(layout_id)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let package_name = package_name.clone();
    let layout_id = *layout_id;
    call.write_field(
        &receiver,
        &remote_views_field("mPackage", "Ljava/lang/String;"),
        package_name,
    );
    call.write_field(
        &receiver,
        &remote_views_field("mLayoutId", "I"),
        DexValue::Int(layout_id),
    );
    let key = call.value_identity_key(&receiver);
    call.app_mut().remote_views_actions.entry(key).or_default();
    Ok(Some(DexExecutionResult::Void))
}

fn remote_views_get_package(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let val = call
        .read_field(
            &receiver,
            &remote_views_field("mPackage", "Ljava/lang/String;"),
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

fn remote_views_get_layout_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let layout_id = match call.read_field(&receiver, &remote_views_field("mLayoutId", "I")) {
        Some(DexValue::Int(id)) => id,
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Int(layout_id)))
}

// cite: frameworks-base RemoteViews.java#setTextViewText
fn remote_views_set_text_view_text(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), text]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let view_id = *view_id;
    let text = text.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetTextViewText(view_id, text),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setChronometer
fn remote_views_set_chronometer(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, view_id, base, format, started) = match args {
        [r, DexValue::Int(id), DexValue::Long(b), fmt, DexValue::Int(s)] => {
            (r.clone(), *id, *b, fmt.clone(), *s != 0)
        }
        [r, DexValue::Int(id), DexValue::Long(b), _, fmt, DexValue::Int(s)] => {
            (r.clone(), *id, *b, fmt.clone(), *s != 0)
        }
        _ => return Ok(None),
    };
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetChronometer(view_id, base, format, started),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setImageViewResource
fn remote_views_set_image_view_resource(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::Int(res_id)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetImageViewResource(*view_id, *res_id),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setImageViewBitmap
fn remote_views_set_image_view_bitmap(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), bitmap]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let bitmap = bitmap.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetImageViewBitmap(*view_id, bitmap),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setOnClickPendingIntent
fn remote_views_set_on_click_pending_intent(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), pending_intent]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let pending_intent = pending_intent.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetOnClickPendingIntent(*view_id, pending_intent),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setViewVisibility
fn remote_views_set_view_visibility(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::Int(visibility)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetViewVisibility(*view_id, *visibility),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setTextColor
fn remote_views_set_text_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::Int(color)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetTextColor(*view_id, *color),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setContentDescription
fn remote_views_set_content_description(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), desc]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let desc = desc.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetContentDescription(*view_id, desc),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setInt
fn remote_views_set_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::String(method), DexValue::Int(value)]) =
        call.args()
    else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetInt(*view_id, method.to_string(), *value),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setBoolean
fn remote_views_set_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::String(method), DexValue::Int(value)]) =
        call.args()
    else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetBoolean(*view_id, method.to_string(), *value != 0),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setString
fn remote_views_set_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::String(method), value]) = call.args()
    else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let method = method.to_string();
    let value = value.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetString(*view_id, method, value),
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base RemoteViews.java#setCharSequence
fn remote_views_set_char_sequence(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(view_id), DexValue::String(method), value]) = call.args()
    else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let method = method.to_string();
    let value = value.clone();
    push_action(
        call,
        &receiver,
        RemoteViewAction::SetCharSequence(*view_id, method, value),
    );
    Ok(Some(DexExecutionResult::Void))
}
