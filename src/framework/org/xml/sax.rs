use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Attributes.java#Attributes
// cite: libcore EntityResolver.java#EntityResolver
// cite: libcore DTDHandler.java#DTDHandler
// cite: libcore ContentHandler.java#ContentHandler
// cite: libcore ErrorHandler.java#ErrorHandler
// cite: libcore DefaultHandler.java#DefaultHandler
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Lorg/xml/sax/EntityResolver;",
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
        descriptor: "Lorg/xml/sax/DTDHandler;",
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
        descriptor: "Lorg/xml/sax/ContentHandler;",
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
        descriptor: "Lorg/xml/sax/ErrorHandler;",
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
        descriptor: "Lorg/xml/sax/helpers/DefaultHandler;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Lorg/xml/sax/EntityResolver;",
            "Lorg/xml/sax/DTDHandler;",
            "Lorg/xml/sax/ContentHandler;",
            "Lorg/xml/sax/ErrorHandler;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore DefaultHandler.java#DefaultHandler
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Lorg/xml/sax/Attributes;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Attributes.java#getLength, getValue, getQName, getLocalName, getURI
            MethodSpec {
                name: "getLength",
                proto: "()I",
                handler: get_length,
            },
            MethodSpec {
                name: "getValue",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: get_value_by_name,
            },
            MethodSpec {
                name: "getValue",
                proto: "(I)Ljava/lang/String;",
                handler: get_value_by_index,
            },
            MethodSpec {
                name: "getQName",
                proto: "(I)Ljava/lang/String;",
                handler: get_qname,
            },
            MethodSpec {
                name: "getLocalName",
                proto: "(I)Ljava/lang/String;",
                handler: get_local_name,
            },
            MethodSpec {
                name: "getURI",
                proto: "(I)Ljava/lang/String;",
                handler: get_uri,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn sax_attributes(call: &FrameworkCall<'_>) -> Option<Vec<(String, String)>> {
    let key = call.value_identity_key(call.arg(0)?);
    call.io_net().sax_attributes.get(&key).cloned()
}

fn attribute_at<'a>(
    attributes: &'a [(String, String)],
    index: &DexValue,
) -> Option<&'a (String, String)> {
    let DexValue::Int(index) = index else {
        return None;
    };
    usize::try_from(*index)
        .ok()
        .and_then(|index| attributes.get(index))
}

fn string_or_null(value: Option<String>) -> DexValue {
    value.map_or(DexValue::Null, |value| DexValue::String(Rc::from(value)))
}

fn get_length(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(attributes) = sax_attributes(call) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(attributes.len() as i32)))
}

fn get_value_by_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(attributes) = sax_attributes(call) else {
        return Ok(None);
    };
    let Some(DexValue::String(name)) = call.arg(1) else {
        return Ok(None);
    };
    let value = attributes
        .iter()
        .find(|(attribute_name, _)| {
            attribute_name.as_str() == name.as_ref()
                || crate::binary_xml::local_name(attribute_name) == &**name
        })
        .map(|(_, value)| value.clone());
    Ok(Some(DexExecutionResult::Value(string_or_null(value))))
}

fn get_value_by_index(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(attributes) = sax_attributes(call) else {
        return Ok(None);
    };
    let Some(index) = call.arg(1) else {
        return Ok(None);
    };
    let value = attribute_at(&attributes, index).map(|(_, value)| value.clone());
    Ok(Some(DexExecutionResult::Value(string_or_null(value))))
}

fn get_qname(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(attributes) = sax_attributes(call) else {
        return Ok(None);
    };
    let Some(index) = call.arg(1) else {
        return Ok(None);
    };
    let name = attribute_at(&attributes, index).map(|(name, _)| name.clone());
    Ok(Some(DexExecutionResult::Value(string_or_null(name))))
}

fn get_local_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(attributes) = sax_attributes(call) else {
        return Ok(None);
    };
    let Some(index) = call.arg(1) else {
        return Ok(None);
    };
    let name = attribute_at(&attributes, index)
        .map(|(name, _)| crate::binary_xml::local_name(name).to_owned());
    Ok(Some(DexExecutionResult::Value(string_or_null(name))))
}

fn get_uri(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if sax_attributes(call).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        String::new(),
    )))))
}
