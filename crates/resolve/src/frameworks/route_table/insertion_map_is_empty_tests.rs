// codechi:test zit
use super::InsertionMap;

#[test]
fn zut_map_with_an_entry_is_not_empty() {
    let mut map = InsertionMap::default();
    assert!(map.is_empty());
    map.insert("a".into(), 1);
    assert!(!map.is_empty());
}
