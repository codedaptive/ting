// codechi:test zit
use super::InsertionMap;

// Insertion order, not key order (fork JavaScript `Map` iteration).
#[test]
fn zut_iterates_in_insertion_order() {
    let mut map = InsertionMap::default();
    map.insert("z".into(), 1);
    map.insert("a".into(), 2);
    assert_eq!(map.iter().collect::<Vec<_>>(), [("z", &1), ("a", &2)]);
}
