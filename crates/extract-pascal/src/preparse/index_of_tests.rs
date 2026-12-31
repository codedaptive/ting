// codechi:test zut
use super::index_of::index_of;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn index_of_finds_the_first_match_from_the_start_index() {
    let s = units("a*)b*)");
    assert_eq!(index_of(&s, &units("*)"), 0), Some(1));
    assert_eq!(index_of(&s, &units("*)"), 2), Some(4));
}

#[test]
fn index_of_finds_nothing_past_the_end_or_without_a_match() {
    let s = units("abc");
    assert_eq!(index_of(&s, &units("}"), 0), None);
    assert_eq!(index_of(&s, &units("c"), 3), None);
    assert_eq!(index_of(&s, &units("c"), 9), None);
}
