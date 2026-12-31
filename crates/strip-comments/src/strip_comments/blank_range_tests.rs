// codechi:test zut
//! Blanking a range keeps newlines.

use super::blank_range::blank_range;

#[test]
fn spaces_replace_everything_but_newlines() {
    let mut buf = b"ab\ncd".to_vec();
    blank_range(&mut buf, 1, 5);
    assert_eq!(buf, b"a \n  ");
}

#[test]
fn an_end_past_the_buffer_is_clamped_and_an_empty_range_changes_nothing() {
    let mut buf = b"abc".to_vec();
    blank_range(&mut buf, 2, 99);
    assert_eq!(buf, b"ab ");
    blank_range(&mut buf, 1, 1);
    assert_eq!(buf, b"ab ");
}
