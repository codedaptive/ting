// codechi:test zit
use super::InsertionMap;

// JavaScript `Map.set`: a key set again keeps its first position and takes the new value.
#[test]
fn zut_reinserted_key_keeps_its_position_and_takes_the_new_value() {
    let mut map = InsertionMap::default();
    map.insert("b".into(), 1);
    map.insert("a".into(), 2);
    map.insert("b".into(), 3);
    assert_eq!(map.iter().collect::<Vec<_>>(), [("b", &3), ("a", &2)]);
}
