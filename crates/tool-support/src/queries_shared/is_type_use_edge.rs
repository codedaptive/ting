use ::shared::EdgeKind;
use serde_json::{Map, Value};

pub fn is_type_use_edge(kind: EdgeKind, metadata: Option<&Map<String, Value>>) -> bool {
    kind == EdgeKind::References && metadata.and_then(|m| m.get("typeQualified")) == Some(&Value::Bool(true))
}
