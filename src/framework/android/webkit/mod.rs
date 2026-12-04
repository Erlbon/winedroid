use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base MimeTypeMap.java#MimeTypeMap
// cite: frameworks-base WebView.java#WebView, getSettings, setWebViewClient, setDownloadListener, loadUrl, loadData, loadDataWithBaseURL, stopLoading, destroy
// cite: frameworks-base WebSettings.java#WebSettings, getUserAgentString, setUserAgentString, setJavaScriptEnabled, setSupportMultipleWindows, setSavePassword
// cite: frameworks-base WebViewClient.java#WebViewClient
// cite: frameworks-base DownloadListener.java#DownloadListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/webkit/DownloadListener;",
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
        descriptor: "Landroid/webkit/WebViewClient;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/webkit/WebSettings;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getUserAgentString",
                proto: "()Ljava/lang/String;",
                handler: web_settings_get_user_agent,
            },
            MethodSpec {
                name: "setUserAgentString",
                proto: "(Ljava/lang/String;)V",
                handler: web_settings_set_user_agent,
            },
            MethodSpec {
                name: "setJavaScriptEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSupportMultipleWindows",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSavePassword",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setDomStorageEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setCacheMode",
                proto: "(I)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/webkit/WebView;",
        superclass: Some("Landroid/view/ViewGroup;"),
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
                name: "getSettings",
                proto: "()Landroid/webkit/WebSettings;",
                handler: web_view_get_settings,
            },
            MethodSpec {
                name: "setWebViewClient",
                proto: "(Landroid/webkit/WebViewClient;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setDownloadListener",
                proto: "(Landroid/webkit/DownloadListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "loadUrl",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "loadData",
                proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "loadDataWithBaseURL",
                proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "stopLoading",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "destroy",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setScrollBarStyle",
                proto: "(I)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
    descriptor: "Landroid/webkit/MimeTypeMap;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base MimeTypeMap.java#getSingleton
        MethodSpec {
            name: "getSingleton",
            proto: "()Landroid/webkit/MimeTypeMap;",
            handler: get_singleton,
        },
        // cite: frameworks-base MimeTypeMap.java#getMimeTypeFromExtension
        MethodSpec {
            name: "getMimeTypeFromExtension",
            proto: "(Ljava/lang/String;)Ljava/lang/String;",
            handler: get_mime_type_from_extension,
        },
        // cite: frameworks-base MimeTypeMap.java#hasMimeType
        MethodSpec {
            name: "hasMimeType",
            proto: "(Ljava/lang/String;)Z",
            handler: has_mime_type,
        },
        // cite: frameworks-base MimeTypeMap.java#hasExtension
        MethodSpec {
            name: "hasExtension",
            proto: "(Ljava/lang/String;)Z",
            handler: has_extension,
        },
        // cite: frameworks-base MimeTypeMap.java#getExtensionFromMimeType
        MethodSpec {
            name: "getExtensionFromMimeType",
            proto: "(Ljava/lang/String;)Ljava/lang/String;",
            handler: get_extension_from_mime_type,
        },
    ],
}];

// cite: frameworks-base MimeTypeMap.java#getMimeTypeFromExtension
const MIME_TYPE_TABLE: &[(&str, &str)] = &[
    ("txt", "text/plain"),
    ("html", "text/html"),
    ("htm", "text/html"),
    ("css", "text/css"),
    ("csv", "text/csv"),
    ("xml", "text/xml"),
    ("json", "application/json"),
    ("pdf", "application/pdf"),
    ("zip", "application/zip"),
    ("gz", "application/gzip"),
    ("tar", "application/x-tar"),
    ("apk", "application/vnd.android.package-archive"),
    ("doc", "application/msword"),
    ("xls", "application/vnd.ms-excel"),
    ("ppt", "application/vnd.ms-powerpoint"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("bmp", "image/bmp"),
    ("webp", "image/webp"),
    ("svg", "image/svg+xml"),
    ("ico", "image/x-icon"),
    ("mp3", "audio/mpeg"),
    ("ogg", "audio/ogg"),
    ("wav", "audio/x-wav"),
    ("flac", "audio/flac"),
    ("m4a", "audio/mp4"),
    ("mp4", "video/mp4"),
    ("3gp", "video/3gpp"),
    ("mkv", "video/x-matroska"),
    ("webm", "video/webm"),
    ("avi", "video/avi"),
    ("mov", "video/quicktime"),
];

fn mime_type_for_extension(extension: &str) -> Option<&'static str> {
    MIME_TYPE_TABLE
        .iter()
        .find(|(candidate, _)| *candidate == extension)
        .map(|(_, mime_type)| *mime_type)
}

fn extension_for_mime_type(mime_type: &str) -> Option<&'static str> {
    MIME_TYPE_TABLE
        .iter()
        .find(|(_, candidate)| *candidate == mime_type)
        .map(|(extension, _)| *extension)
}

fn get_singleton(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/webkit/MimeTypeMap;.singleton"),
    ))))
}

fn get_mime_type_from_extension(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::String(extension) = &args[1] else {
        return Ok(None);
    };
    let value = match mime_type_for_extension(&extension.to_ascii_lowercase()) {
        Some(mime_type) => DexValue::String(Rc::from(mime_type)),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(value)))
}

fn has_mime_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::String(mime_type) = &args[1] else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(
        extension_for_mime_type(&mime_type.to_ascii_lowercase()).is_some(),
    ))))
}

fn has_extension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::String(extension) = &args[1] else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(
        mime_type_for_extension(&extension.to_ascii_lowercase()).is_some(),
    ))))
}

fn get_extension_from_mime_type(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::String(mime_type) = &args[1] else {
        return Ok(None);
    };
    let value = match extension_for_mime_type(&mime_type.to_ascii_lowercase()) {
        Some(extension) => DexValue::String(Rc::from(extension)),
        None => DexValue::Null,
    };
    Ok(Some(DexExecutionResult::Value(value)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn web_view_settings_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/webkit/WebView;".to_owned(),
        name: "mSettings".to_owned(),
        type_descriptor: "Landroid/webkit/WebSettings;".to_owned(),
    }
}

fn web_settings_user_agent_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/webkit/WebSettings;".to_owned(),
        name: "mUserAgent".to_owned(),
        type_descriptor: "Ljava/lang/String;".to_owned(),
    }
}

// cite: frameworks-base WebView.java#getSettings
fn web_view_get_settings(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    if let Some(existing) = call.read_field(&receiver, &web_view_settings_field()) {
        if existing != DexValue::Null {
            return Ok(Some(DexExecutionResult::Value(existing)));
        }
    }
    let settings = call.alloc_object("Landroid/webkit/WebSettings;");
    call.write_field(&receiver, &web_view_settings_field(), settings.clone());
    Ok(Some(DexExecutionResult::Value(settings)))
}

// cite: frameworks-base WebSettings.java#getUserAgentString
fn web_settings_get_user_agent(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    if let Some(DexValue::String(ua)) = call.read_field(receiver, &web_settings_user_agent_field())
    {
        return Ok(Some(DexExecutionResult::Value(DexValue::String(ua))));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Mobile Safari/537.36",
    )))))
}

// cite: frameworks-base WebSettings.java#setUserAgentString
fn web_settings_set_user_agent(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, ua]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let ua = ua.clone();
    call.write_field(&receiver, &web_settings_user_agent_field(), ua);
    Ok(Some(DexExecutionResult::Void))
}
