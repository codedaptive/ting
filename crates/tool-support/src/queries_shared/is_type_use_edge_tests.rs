// codechi:test zut
use super::is_type_use_edge;
use ::shared::EdgeKind::{Calls, Imports, References};
use serde_json::{json, Value};

#[test]
fn only_references_with_boolean_true_are_type_uses() {
    for (kind, metadata, expected) in [
        (References, json!({"typeQualified": true}), true),
        (References, json!({"typeQualified": false}), false),
        (References, json!({"typeQualified": "true"}), false),
        (References, json!({"typeQualified": 1}), false),
        (References, json!({"typeQualified": null}), false),
        (References, json!({}), false),
        (References, Value::Null, false),
        (Calls, json!({"typeQualified": true}), false),
        (Imports, json!({"typeQualified": true}), false),
    ] {
        assert_eq!(is_type_use_edge(kind, metadata.as_object()), expected, "{kind:?} {metadata}");
    }
}
