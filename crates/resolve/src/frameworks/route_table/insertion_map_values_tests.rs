// codechi:test zit
use super::InsertionMap;

// Insertion order, not key order (fork JavaScript `Map` iteration).
#[test]
fn zut_values_come_in_insertion_order() {
    let mut map = InsertionMap::default();
    map.insert("z".into(), 1);
    map.insert("a".into(), 2);
    assert_eq!(map.values().collect::<Vec<_>>(), [&1, &2]);
}
