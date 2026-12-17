// codechi:test zut
use super::last_index_of::last_index_of;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn last_index_of_searches_back_from_the_index() {
    let s = units("{a}{b}");
    assert_eq!(last_index_of(&s, &units("{"), 5), Some(3));
    assert_eq!(last_index_of(&s, &units("{"), 2), Some(0));
}

#[test]
fn last_index_of_at_zero_still_checks_index_zero() {
    // "{}".lastIndexOf("{", -1) is 0 in JavaScript: the start index clamps to 0.
    assert_eq!(last_index_of(&units("{}"), &units("{"), 0), Some(0));
    assert_eq!(last_index_of(&units("*)"), &units("(*"), 0), None);
}

#[test]
fn last_index_of_clamps_a_start_past_the_end() {
    assert_eq!(last_index_of(&units("ab(*"), &units("(*"), 99), Some(2));
    assert_eq!(last_index_of(&units(""), &units("{"), 0), None);
}
