use std::rc::Rc;

use crate::dex_interpreter::DexValue;
use crate::framework::prelude::map_identity_key;
use crate::framework::vm::FrameworkVm;

fn resolve_meta_data_dex_value(
    vm: &dyn FrameworkVm,
    value: &crate::manifest::MetaDataValue,
) -> DexValue {
    use crate::manifest::MetaDataValue;
    use crate::resource_table::ResourcePrimitive;
    // cite: frameworks-base PackageParser.java#parseMetaData
    match value {
        MetaDataValue::String(s) => DexValue::String(Rc::from(s.as_str())),
        MetaDataValue::Integer(i) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{i}")))
        }
        MetaDataValue::Boolean(b) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Boolean;:{b}")))
        }
        MetaDataValue::Float(f) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Float;:{:08x}", f.to_bits())))
        }
        MetaDataValue::ResourceId(res_id) => {
            DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", *res_id as i32)))
        }
        MetaDataValue::Reference(res_id) => match vm.resolve_resource_value(*res_id) {
            Ok(Some(rv)) => match rv.value {
                ResourcePrimitive::Integer(i) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{i}")))
                }
                ResourcePrimitive::Hex(h) | ResourcePrimitive::Color(h) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", h as i32)))
                }
                ResourcePrimitive::Boolean(b) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Boolean;:{b}")))
                }
                ResourcePrimitive::Float(bits) => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Float;:{bits:08x}")))
                }
                ResourcePrimitive::String(s) => DexValue::String(Rc::from(s.as_str())),
                _ => {
                    DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", *res_id as i32)))
                }
            },
            _ => DexValue::Reference(Rc::from(format!("Ljava/lang/Integer;:{}", *res_id as i32))),
        },
    }
}

// cite: frameworks-base PackageItemInfo.java#metaData
pub(crate) fn build_meta_data_bundle(
    vm: &dyn FrameworkVm,
    entries: &[crate::manifest::MetaDataEntry],
) -> DexValue {
    let bundle = vm.allocate_object("Landroid/os/Bundle;".to_owned());
    let key = map_identity_key(&bundle);
    let resolved: Vec<(String, DexValue)> = entries
        .iter()
        .map(|entry| {
            (
                entry.name.clone(),
                resolve_meta_data_dex_value(vm, &entry.value),
            )
        })
        .collect();
    let mut collections = vm.framework().collections.borrow_mut();
    for (name, value) in resolved {
        collections
            .bundle_entries
            .insert((key.clone(), name), value);
    }
    bundle
}
