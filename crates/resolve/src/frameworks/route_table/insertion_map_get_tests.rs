// codechi:test zit
use super::InsertionMap;

#[test]
fn zut_get_finds_the_value_of_a_key() {
    let mut map = InsertionMap::default();
    map.insert("a".into(), 1);
    map.insert("b".into(), 2);
    assert_eq!(map.get("b"), Some(&2));
}

#[test]
fn zut_get_of_a_missing_key_is_none() {
    let mut map = InsertionMap::default();
    map.insert("a".into(), 1);
    assert_eq!(map.get("z"), None);
}
