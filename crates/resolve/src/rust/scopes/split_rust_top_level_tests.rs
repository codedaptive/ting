// codechi:test zut
//! Sibling unit tests of `split_rust_top_level`: a separator splits only at the top level of a written type. A comma inside
//! `<>`, `()`, `[]` or `{}` keeps its part whole, and the `>` of an arrow `->` closes no angle bracket.

use super::split_rust_top_level::split_rust_top_level;

#[test]
fn a_comma_inside_angle_brackets_does_not_split() {
    assert_eq!(
        split_rust_top_level("HashMap<K, V>, u8", b','),
        vec!["HashMap<K, V>", "u8"]
    );
}

#[test]
fn commas_inside_parens_and_brackets_do_not_split() {
    assert_eq!(
        split_rust_top_level("(A, B), [C; 2], D", b','),
        vec!["(A, B)", "[C; 2]", "D"]
    );
}

/// Enhanced control: the `>` of `->` must not close the angle bracket count, or the comma after `u8` would be lost.
#[test]
fn an_arrow_closes_no_angle_bracket_so_the_split_still_happens() {
    assert_eq!(
        split_rust_top_level("F: Fn(u8) -> u8, G", b','),
        vec!["F: Fn(u8) -> u8", "G"]
    );
}

#[test]
fn parts_are_trimmed_and_empty_parts_are_dropped() {
    assert_eq!(split_rust_top_level(" a ,, b ,", b','), vec!["a", "b"]);
}

#[test]
fn a_plus_splits_bounds_at_the_top_level_only() {
    assert_eq!(
        split_rust_top_level("Read + Fn(u8) -> u8 + Send", b'+'),
        vec!["Read", "Fn(u8) -> u8", "Send"]
    );
}
