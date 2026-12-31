use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::OverrideRows;
use crate::row::ABSENT_COORDINATE;
use crate::EdgeKey;

impl OverrideRows {
    pub(in crate::database::overlay) fn edge(key: &EdgeKey) -> Self {
        let coordinate = |value: Option<u32>| TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from));
        Self {
            table: "edge_overrides",
            causes: "edge_override_causes",
            takes_synthesis: true,
            key: BTreeMap::from([
                ("source".into(), TypedValue::Text(key.source.clone())),
                ("target".into(), TypedValue::Text(key.target.clone())),
                ("kind".into(), TypedValue::Text(key.kind.as_str().into())),
                ("line".into(), coordinate(key.line)),
                ("col".into(), coordinate(key.col)),
            ]),
        }
    }
}
