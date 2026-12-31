// codechi:test zit
use super::InsertionMap;

// A value type with no `Default` still has an empty map.
#[test]
fn zut_default_map_is_empty() {
    struct NoDefault;
    assert!(InsertionMap::<NoDefault>::default().entries.is_empty());
}
