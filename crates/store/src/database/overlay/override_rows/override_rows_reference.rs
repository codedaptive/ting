use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::OverrideRows;
use crate::ReferenceKey;

impl OverrideRows {
    pub(in crate::database::overlay) fn reference(key: &ReferenceKey) -> Self {
        Self {
            table: "reference_overrides",
            causes: "reference_override_causes",
            takes_synthesis: false,
            key: BTreeMap::from([
                ("from_node_id".into(), TypedValue::Text(key.from_node_id.clone())),
                ("reference_name".into(), TypedValue::Text(key.reference_name.clone())),
                ("reference_kind".into(), TypedValue::Text(key.reference_kind.as_str().into())),
                ("line".into(), TypedValue::Int(i64::from(key.line))),
                ("col".into(), TypedValue::Int(i64::from(key.col))),
            ]),
        }
    }
}
