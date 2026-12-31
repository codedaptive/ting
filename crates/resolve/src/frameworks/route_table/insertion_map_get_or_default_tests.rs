// codechi:test zit
use super::InsertionMap;

#[test]
fn zut_new_key_is_appended_with_a_default_value() {
    let mut map: InsertionMap<Vec<u8>> = InsertionMap::default();
    map.insert("a".into(), vec![1]);
    map.get_or_default("b").push(2);
    assert_eq!(map.iter().collect::<Vec<_>>(), [("a", &vec![1]), ("b", &vec![2])]);
}

#[test]
fn zut_existing_key_returns_its_value() {
    let mut map: InsertionMap<Vec<u8>> = InsertionMap::default();
    map.insert("a".into(), vec![1]);
    map.get_or_default("a").push(2);
    assert_eq!(map.get("a"), Some(&vec![1, 2]));
}
