// codechi:test zut
use super::word_end::word_end;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn word_end_stops_at_the_first_non_identifier_unit() {
    assert_eq!(word_end(&units("ab1_c.d"), 0), 5);
    assert_eq!(word_end(&units("x&y"), 0), 1);
}

#[test]
fn word_end_counts_utf16_units() {
    // é is one unit, 😀 two.
    assert_eq!(word_end(&units("é😀a "), 0), 4);
}

#[test]
fn word_end_at_or_past_the_end_is_the_index() {
    assert_eq!(word_end(&units("ab"), 2), 2);
    assert_eq!(word_end(&units("ab"), 5), 5);
}
