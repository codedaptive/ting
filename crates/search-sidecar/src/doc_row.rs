//! `doc_row`: the column values of one `search_docs` row.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::doc_tier::DocTier;

/// The `search_docs` row of node `node_id` in `file_path`, `length` tokens long, in `tier`.
pub fn doc_row(
    node_id: &str,
    file_path: &str,
    length: i64,
    tier: DocTier,
) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("node_id".to_string(), TypedValue::Text(node_id.to_string())),
        (
            "file_path".to_string(),
            TypedValue::Text(file_path.to_string()),
        ),
        ("length".to_string(), TypedValue::Int(length)),
        ("tier".to_string(), TypedValue::Int(tier as i64)),
    ])
}
