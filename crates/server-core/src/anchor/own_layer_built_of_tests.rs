// codechi:test zut
use super::own_layer_built_of;
use ::store::StoreError;

#[test]
fn own_layer_built_of_is_false_only_for_a_missing_index() {
    let rows = [
        ("not layered", None, None),
        ("no index", Some(Err(StoreError::NoIndex { path: "/held/.ccting".into() })), Some(false)),
        ("another open error", Some(Err(StoreError::ReadOnly)), Some(true)),
    ];
    for (case, opened, expected) in rows {
        assert_eq!(own_layer_built_of(&opened), expected, "{case}");
    }
}
