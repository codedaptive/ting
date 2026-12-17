// codechi:test zut
use super::insert_bounded::insert_bounded;
use std::collections::HashMap;

fn full_map() -> HashMap<usize, String> {
    (0..256).map(|key| (key, format!("value-{key}"))).collect()
}

#[test]
fn inserting_the_256th_entry_keeps_the_other_255() {
    let mut map = full_map();
    map.remove(&255);
    insert_bounded(&mut map, 255, "last".to_string());
    assert_eq!(map.len(), 256);
    assert_eq!(map.get(&0).map(String::as_str), Some("value-0"));
    assert_eq!(map.get(&255).map(String::as_str), Some("last"));
}

#[test]
fn a_new_key_at_the_cap_clears_before_insertion() {
    let mut map = full_map();
    insert_bounded(&mut map, 256, "new".to_string());
    assert_eq!(map, HashMap::from([(256, "new".to_string())]));
}

#[test]
fn replacing_an_existing_key_at_the_cap_also_clears_before_insertion() {
    let mut map = full_map();
    insert_bounded(&mut map, 42, "replacement".to_string());
    assert_eq!(map, HashMap::from([(42, "replacement".to_string())]));
}

#[test]
fn replacing_below_the_cap_keeps_unrelated_entries() {
    let mut map = HashMap::from([(1, "one".to_string()), (2, "two".to_string())]);
    insert_bounded(&mut map, 1, "updated".to_string());
    assert_eq!(
        map,
        HashMap::from([(1, "updated".to_string()), (2, "two".to_string())])
    );
}
