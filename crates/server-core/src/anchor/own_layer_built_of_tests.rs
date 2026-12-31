// codechi:test zut
use super::own_layer_built_of;
use ::store::StoreError;

#[test]
fn own_layer_built_of_requires_a_compatible_index() {
    let rows = [
        ("not layered", None, None),
        ("no index", Some(Err(StoreError::NoIndex { path: "/held/.ccting".into() })), Some(false)),
        ("older", Some(Err(StoreError::SchemaVersion { found: 1, expected: 2 })), Some(false)),
        ("newer", Some(Err(StoreError::SchemaVersion { found: 3, expected: 2 })), Some(false)),
        ("unreadable", Some(Err(StoreError::SchemaVersion { found: 0, expected: 2 })), Some(true)),
        ("another open error", Some(Err(StoreError::ReadOnly)), Some(true)),
    ];
    for (case, opened, expected) in rows {
        assert_eq!(own_layer_built_of(&opened), expected, "{case}");
    }
}
