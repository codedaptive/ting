// codechi:test zut
use super::prefix_upper_bound::prefix_upper_bound;

#[test]
fn bumps_the_last_character() {
    assert_eq!(prefix_upper_bound("al").as_deref(), Some("am"));
    assert_eq!(prefix_upper_bound("caf\u{e9}").as_deref(), Some("caf\u{ea}"));
}

#[test]
fn drops_trailing_maximum_characters_first() {
    assert_eq!(prefix_upper_bound("a\u{10FFFF}\u{10FFFF}").as_deref(), Some("b"));
}

#[test]
fn steps_over_the_surrogate_gap() {
    assert_eq!(prefix_upper_bound("x\u{D7FF}").as_deref(), Some("x\u{E000}"));
}

#[test]
fn has_no_upper_end_when_nothing_is_left() {
    assert_eq!(prefix_upper_bound(""), None);
    assert_eq!(prefix_upper_bound("\u{10FFFF}"), None);
}
