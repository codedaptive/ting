use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use ::shared::ReferenceKind;
use super::parked_tail::parked_tail;

pub(in crate::database) fn parked_values(
    reference_name: &str,
    reference_kind: ReferenceKind,
) -> BTreeMap<String, TypedValue> {
    let (tail, parked) = parked_tail(reference_name, reference_kind);
    BTreeMap::from([
        ("status".to_string(), TypedValue::Text("failed".into())),
        ("name_tail".to_string(), TypedValue::Text(tail)),
        ("module_parked".to_string(), TypedValue::Int(parked)),
    ])
}
