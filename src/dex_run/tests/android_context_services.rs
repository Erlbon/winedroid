use super::super::*;
use super::helpers::*;

// cite: frameworks-base Context.java#getSystemService, POWER_SERVICE
#[test]
fn builtin_context_get_system_service_returns_named_reference() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::String(std::rc::Rc::from("power")),
    ]);

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Landroid/os/PowerManager;:power")
        )))
    );
}

// cite: frameworks-base Context.java#getSystemService, CONNECTIVITY_SERVICE
#[test]
fn frameworks_system_service_registry_returns_connectivity_manager() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::String(std::rc::Rc::from("connectivity")),
    ]);

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Landroid/net/ConnectivityManager;:connectivity")
        )))
    );
}

// cite: frameworks-base SystemServiceRegistry.java#ACCESSIBILITY_SERVICE, AccessibilityManager
#[test]
fn frameworks_system_service_registry_returns_typed_accessibility_manager() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::String(std::rc::Rc::from("accessibility")),
    ]);
    let expected = DexValue::Reference(std::rc::Rc::from(
        "Landroid/view/accessibility/AccessibilityManager;:accessibility",
    ));

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(expected.clone()))
    );
    assert!(program.value_matches_type(
        &expected,
        "Landroid/view/accessibility/AccessibilityManager;"
    ));
}

// cite: frameworks-base SystemServiceRegistry.java#CLIPBOARD_SERVICE, ClipboardManager
// cite: frameworks-base ClipboardManager.java#ClipboardManager
#[test]
fn frameworks_system_service_registry_returns_clipboard_manager() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::String(std::rc::Rc::from("clipboard")),
    ]);
    let expected = DexValue::Reference(std::rc::Rc::from(
        "Landroid/content/ClipboardManager;:clipboard",
    ));

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(expected.clone()))
    );
    assert!(program.value_matches_type(&expected, "Landroid/content/ClipboardManager;"));
    assert!(program.value_matches_type(&expected, "Landroid/text/ClipboardManager;"));
}

// cite: frameworks-base SystemServiceRegistry.java#VIBRATOR_MANAGER_SERVICE, VibratorManager, SystemVibratorManager
// cite: frameworks-base SystemVibratorManager.java#SystemVibratorManager
#[test]
fn frameworks_system_service_registry_returns_system_vibrator_manager() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::String(std::rc::Rc::from("vibrator_manager")),
    ]);
    let expected = DexValue::Reference(std::rc::Rc::from(
        "Landroid/os/SystemVibratorManager;:vibrator_manager",
    ));

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(expected.clone()))
    );
    assert!(program.value_matches_type(&expected, "Landroid/os/VibratorManager;"));
}

// cite: frameworks-base SystemServiceRegistry.java#WINDOW_SERVICE, WindowManager
// cite: frameworks-base WindowManagerImpl.java#WindowManagerImpl
#[test]
fn frameworks_system_service_registry_returns_window_manager_impl() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::String(std::rc::Rc::from("window")),
    ]);
    let expected =
        DexValue::Reference(std::rc::Rc::from("Landroid/view/WindowManagerImpl;:window"));

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(expected.clone()))
    );
    assert!(program.value_matches_type(&expected, "Landroid/view/WindowManager;"));
}

#[test]
fn builtin_context_get_system_service_class_returns_typed_service_reference() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/Class;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::Reference(std::rc::Rc::from(
            "Ljava/lang/Class;:Landroid/view/autofill/AutofillManager;",
        )),
    ]);

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Landroid/view/autofill/AutofillManager;:autofill")
        )))
    );
}

// cite: frameworks-base Context.java#getSystemService
// cite: frameworks-base SystemServiceRegistry.java#VIBRATOR_MANAGER_SERVICE, VibratorManager, SystemVibratorManager
#[test]
fn frameworks_context_system_service_by_class_uses_runtime_service_type() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getSystemService".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: vec!["Ljava/lang/Class;".to_owned()],
        },
    };
    let invocation = test_invocation(vec![
        DexValue::Reference(std::rc::Rc::from("context")),
        DexValue::Reference(std::rc::Rc::from(
            "Ljava/lang/Class;:Landroid/os/VibratorManager;",
        )),
    ]);

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&invocation)),
        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Landroid/os/SystemVibratorManager;:vibrator_manager")
        )))
    );
}

#[test]
fn builtin_context_get_main_looper_returns_main_looper() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getMainLooper".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "L".to_owned(),
            return_type: "Landroid/os/Looper;".to_owned(),
            parameters: Vec::new(),
        },
    };

    assert_eq!(
        program.invoke_builtin_method(&method, None),
        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Landroid/os/Looper;:main")
        )))
    );
}

#[test]
// cite: frameworks-base ContextImpl.java#getClassLoader
fn builtin_context_get_class_loader_returns_application_loader() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "getClassLoader".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "L".to_owned(),
            return_type: "Ljava/lang/ClassLoader;".to_owned(),
            parameters: Vec::new(),
        },
    };

    assert_eq!(
        program.invoke_builtin_method(&method, None),
        Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Ljava/lang/ClassLoader;.app")
        )))
    );
}

// cite: libcore Duration.java#ofMillis, ofSeconds, toNanos, toMillis, isZero
// cite: libcore LocalTime.java#ofNanoOfDay, toNanoOfDay, format
// cite: libcore DateTimeFormatter.java#ofPattern
#[test]
fn java_time_duration_and_local_time_format_contract() {
    let program = DexProgram::new(Vec::new());
    let of_millis = DexMethodId {
        class_descriptor: "Ljava/time/Duration;".to_owned(),
        name: "ofMillis".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LJ".to_owned(),
            return_type: "Ljava/time/Duration;".to_owned(),
            parameters: vec!["J".to_owned()],
        },
    };
    let to_nanos = DexMethodId {
        class_descriptor: "Ljava/time/Duration;".to_owned(),
        name: "toNanos".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "J".to_owned(),
            return_type: "J".to_owned(),
            parameters: Vec::new(),
        },
    };
    let of_nano_of_day = DexMethodId {
        class_descriptor: "Ljava/time/LocalTime;".to_owned(),
        name: "ofNanoOfDay".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LJ".to_owned(),
            return_type: "Ljava/time/LocalTime;".to_owned(),
            parameters: vec!["J".to_owned()],
        },
    };
    let of_pattern = DexMethodId {
        class_descriptor: "Ljava/time/format/DateTimeFormatter;".to_owned(),
        name: "ofPattern".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/time/format/DateTimeFormatter;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let format_time = DexMethodId {
        class_descriptor: "Ljava/time/LocalTime;".to_owned(),
        name: "format".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Ljava/lang/String;".to_owned(),
            parameters: vec!["Ljava/time/format/DateTimeFormatter;".to_owned()],
        },
    };

    let Some(DexExecutionResult::Value(duration)) = program.invoke_builtin_method(
        &of_millis,
        Some(&test_invocation(vec![DexValue::Long(65_200)])),
    ) else {
        panic!("Duration.ofMillis should return a Duration");
    };
    assert_eq!(
        program.invoke_builtin_method(&to_nanos, Some(&test_invocation(vec![duration]))),
        Some(DexExecutionResult::Value(DexValue::Long(65_200_000_000)))
    );

    let Some(DexExecutionResult::Value(local_time)) = program.invoke_builtin_method(
        &of_nano_of_day,
        Some(&test_invocation(vec![DexValue::Long(65_200_000_000)])),
    ) else {
        panic!("LocalTime.ofNanoOfDay should return a LocalTime");
    };
    let Some(DexExecutionResult::Value(formatter)) = program.invoke_builtin_method(
        &of_pattern,
        Some(&test_invocation(vec![DexValue::String(std::rc::Rc::from(
            "mm:ss.S",
        ))])),
    ) else {
        panic!("DateTimeFormatter.ofPattern should return a formatter");
    };
    assert_eq!(
        program.invoke_builtin_method(
            &format_time,
            Some(&test_invocation(vec![local_time, formatter])),
        ),
        Some(DexExecutionResult::Value(DexValue::String(
            std::rc::Rc::from("01:05.2")
        )))
    );
}

// cite: frameworks-base AudioRecord.java#getMinBufferSize, startRecording, stop, getRecordingState
// cite: frameworks-base MediaFormat.java#createAudioFormat, setInteger, getInteger
// cite: frameworks-base MediaCodec.java#createEncoderByType, configure, start, dequeueInputBuffer, queueInputBuffer, dequeueOutputBuffer
#[test]
fn audio_record_and_media_codec_contract() {
    let program = DexProgram::new(Vec::new());
    let min_buf = DexMethodId {
        class_descriptor: "Landroid/media/AudioRecord;".to_owned(),
        name: "getMinBufferSize".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "IIII".to_owned(),
            return_type: "I".to_owned(),
            parameters: vec!["I".to_owned(), "I".to_owned(), "I".to_owned()],
        },
    };
    assert_eq!(
        program.invoke_builtin_method(
            &min_buf,
            Some(&test_invocation(vec![
                DexValue::Int(16_000),
                DexValue::Int(16),
                DexValue::Int(2),
            ])),
        ),
        Some(DexExecutionResult::Int(3200))
    );

    let create_format = DexMethodId {
        class_descriptor: "Landroid/media/MediaFormat;".to_owned(),
        name: "createAudioFormat".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LLII".to_owned(),
            return_type: "Landroid/media/MediaFormat;".to_owned(),
            parameters: vec![
                "Ljava/lang/String;".to_owned(),
                "I".to_owned(),
                "I".to_owned(),
            ],
        },
    };
    let get_int = DexMethodId {
        class_descriptor: "Landroid/media/MediaFormat;".to_owned(),
        name: "getInteger".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "IL".to_owned(),
            return_type: "I".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let Some(DexExecutionResult::Value(fmt)) = program.invoke_builtin_method(
        &create_format,
        Some(&test_invocation(vec![
            DexValue::String(std::rc::Rc::from("audio/mp4a-latm")),
            DexValue::Int(16_000),
            DexValue::Int(1),
        ])),
    ) else {
        panic!("MediaFormat.createAudioFormat should return a format");
    };
    assert_eq!(
        program.invoke_builtin_method(
            &get_int,
            Some(&test_invocation(vec![
                fmt.clone(),
                DexValue::String(std::rc::Rc::from("sample-rate")),
            ])),
        ),
        Some(DexExecutionResult::Int(16_000))
    );

    let create_encoder = DexMethodId {
        class_descriptor: "Landroid/media/MediaCodec;".to_owned(),
        name: "createEncoderByType".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LL".to_owned(),
            return_type: "Landroid/media/MediaCodec;".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };
    let configure = DexMethodId {
        class_descriptor: "Landroid/media/MediaCodec;".to_owned(),
        name: "configure".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "VLLLI".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec![
                "Landroid/media/MediaFormat;".to_owned(),
                "Landroid/view/Surface;".to_owned(),
                "Landroid/media/MediaCrypto;".to_owned(),
                "I".to_owned(),
            ],
        },
    };
    let start = DexMethodId {
        class_descriptor: "Landroid/media/MediaCodec;".to_owned(),
        name: "start".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "V".to_owned(),
            return_type: "V".to_owned(),
            parameters: Vec::new(),
        },
    };
    let dequeue_out = DexMethodId {
        class_descriptor: "Landroid/media/MediaCodec;".to_owned(),
        name: "dequeueOutputBuffer".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "ILJ".to_owned(),
            return_type: "I".to_owned(),
            parameters: vec![
                "Landroid/media/MediaCodec$BufferInfo;".to_owned(),
                "J".to_owned(),
            ],
        },
    };
    let Some(DexExecutionResult::Value(codec)) = program.invoke_builtin_method(
        &create_encoder,
        Some(&test_invocation(vec![DexValue::String(std::rc::Rc::from(
            "audio/mp4a-latm",
        ))])),
    ) else {
        panic!("MediaCodec.createEncoderByType should return a codec");
    };
    assert_eq!(
        program.invoke_builtin_method(
            &configure,
            Some(&test_invocation(vec![
                codec.clone(),
                fmt,
                DexValue::Null,
                DexValue::Null,
                DexValue::Int(1),
            ])),
        ),
        Some(DexExecutionResult::Void)
    );
    assert_eq!(
        program.invoke_builtin_method(&start, Some(&test_invocation(vec![codec.clone()]))),
        Some(DexExecutionResult::Void)
    );
    let info = program.allocate_object("Landroid/media/MediaCodec$BufferInfo;".to_owned());
    assert_eq!(
        program.invoke_builtin_method(
            &dequeue_out,
            Some(&test_invocation(vec![codec, info, DexValue::Long(0)])),
        ),
        Some(DexExecutionResult::Int(-2))
    );
}

// cite: libcore Objects.java#equals
// cite: libcore Deque.java#Deque
#[test]
fn objects_equals_and_array_deque_methods_contract() {
    let program = DexProgram::new(Vec::new());
    let equals = DexMethodId {
        class_descriptor: "Ljava/util/Objects;".to_owned(),
        name: "equals".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "ZLL".to_owned(),
            return_type: "Z".to_owned(),
            parameters: vec![
                "Ljava/lang/Object;".to_owned(),
                "Ljava/lang/Object;".to_owned(),
            ],
        },
    };
    assert_eq!(
        program.invoke_builtin_method(
            &equals,
            Some(&test_invocation(vec![DexValue::Null, DexValue::Null])),
        ),
        Some(DexExecutionResult::Int(1))
    );
    assert_eq!(
        program.invoke_builtin_method(
            &equals,
            Some(&test_invocation(vec![
                DexValue::String(std::rc::Rc::from("a")),
                DexValue::String(std::rc::Rc::from("a")),
            ])),
        ),
        Some(DexExecutionResult::Int(1))
    );
    assert_eq!(
        program.invoke_builtin_method(
            &equals,
            Some(&test_invocation(vec![
                DexValue::String(std::rc::Rc::from("a")),
                DexValue::Null,
            ])),
        ),
        Some(DexExecutionResult::Int(0))
    );

    let deque = program.allocate_object("Ljava/util/ArrayDeque;".to_owned());
    let init = DexMethodId {
        class_descriptor: "Ljava/util/ArrayDeque;".to_owned(),
        name: "<init>".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "V".to_owned(),
            return_type: "V".to_owned(),
            parameters: Vec::new(),
        },
    };
    let add_first = DexMethodId {
        class_descriptor: "Ljava/util/Deque;".to_owned(),
        name: "addFirst".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "VL".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec!["Ljava/lang/Object;".to_owned()],
        },
    };
    let get_first = DexMethodId {
        class_descriptor: "Ljava/util/Deque;".to_owned(),
        name: "getFirst".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "L".to_owned(),
            return_type: "Ljava/lang/Object;".to_owned(),
            parameters: Vec::new(),
        },
    };
    let is_empty = DexMethodId {
        class_descriptor: "Ljava/util/Deque;".to_owned(),
        name: "isEmpty".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "Z".to_owned(),
            return_type: "Z".to_owned(),
            parameters: Vec::new(),
        },
    };
    assert_eq!(
        program.invoke_builtin_method(&init, Some(&test_invocation(vec![deque.clone()]))),
        Some(DexExecutionResult::Void)
    );
    assert_eq!(
        program.invoke_builtin_method(&is_empty, Some(&test_invocation(vec![deque.clone()]))),
        Some(DexExecutionResult::Int(1))
    );
    assert_eq!(
        program.invoke_builtin_method(
            &add_first,
            Some(&test_invocation(vec![
                deque.clone(),
                DexValue::String(std::rc::Rc::from("head")),
            ])),
        ),
        Some(DexExecutionResult::Void)
    );
    assert_eq!(
        program.invoke_builtin_method(&is_empty, Some(&test_invocation(vec![deque.clone()]))),
        Some(DexExecutionResult::Int(0))
    );
    assert_eq!(
        program.invoke_builtin_method(&get_first, Some(&test_invocation(vec![deque]))),
        Some(DexExecutionResult::Value(DexValue::String(
            std::rc::Rc::from("head")
        )))
    );
}

// cite: frameworks-base Intent.java#setFlags, addFlags, getFlags, setClass, getComponent
// cite: frameworks-base ContextImpl.java#checkSelfPermission
#[test]
fn intent_component_flags_and_context_null_permission_contracts() {
    let program = DexProgram::new(Vec::new());
    let intent = program.allocate_object("Landroid/content/Intent;".to_owned());
    let context = program.allocate_object("Landroid/app/Activity;".to_owned());
    let init_class = DexMethodId {
        class_descriptor: "Landroid/content/Intent;".to_owned(),
        name: "<init>".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "VLL".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec![
                "Landroid/content/Context;".to_owned(),
                "Ljava/lang/Class;".to_owned(),
            ],
        },
    };
    let set_flags = DexMethodId {
        class_descriptor: "Landroid/content/Intent;".to_owned(),
        name: "setFlags".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LI".to_owned(),
            return_type: "Landroid/content/Intent;".to_owned(),
            parameters: vec!["I".to_owned()],
        },
    };
    let add_flags = DexMethodId {
        class_descriptor: "Landroid/content/Intent;".to_owned(),
        name: "addFlags".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "LI".to_owned(),
            return_type: "Landroid/content/Intent;".to_owned(),
            parameters: vec!["I".to_owned()],
        },
    };
    let get_flags = DexMethodId {
        class_descriptor: "Landroid/content/Intent;".to_owned(),
        name: "getFlags".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "I".to_owned(),
            return_type: "I".to_owned(),
            parameters: Vec::new(),
        },
    };
    let get_component = DexMethodId {
        class_descriptor: "Landroid/content/Intent;".to_owned(),
        name: "getComponent".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "L".to_owned(),
            return_type: "Landroid/content/ComponentName;".to_owned(),
            parameters: Vec::new(),
        },
    };
    let check_self_permission = DexMethodId {
        class_descriptor: "Landroid/content/Context;".to_owned(),
        name: "checkSelfPermission".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "IL".to_owned(),
            return_type: "I".to_owned(),
            parameters: vec!["Ljava/lang/String;".to_owned()],
        },
    };

    program.invoke_builtin_method(
        &init_class,
        Some(&test_invocation(vec![
            intent.clone(),
            context.clone(),
            DexValue::Reference(std::rc::Rc::from("Ljava/lang/Class;:Lcom/example/Target;")),
        ])),
    );
    assert!(matches!(
        program.invoke_builtin_method(&get_component, Some(&test_invocation(vec![intent.clone()]))),
        Some(DexExecutionResult::Value(DexValue::Object(_)))
    ));
    program.invoke_builtin_method(
        &set_flags,
        Some(&test_invocation(vec![intent.clone(), DexValue::Int(0x10)])),
    );
    program.invoke_builtin_method(
        &add_flags,
        Some(&test_invocation(vec![intent.clone(), DexValue::Int(0x04)])),
    );
    assert_eq!(
        program.invoke_builtin_method(&get_flags, Some(&test_invocation(vec![intent]))),
        Some(DexExecutionResult::Int(0x14))
    );
    assert!(matches!(
        program.invoke_builtin_method(
            &check_self_permission,
            Some(&test_invocation(vec![context, DexValue::Null]))
        ),
        Some(DexExecutionResult::Throw(_))
    ));
}
