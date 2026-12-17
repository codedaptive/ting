// codechi:test zut
//! `name_column` finds where a reference's name starts on its line.

use super::name_column::name_column;

// Fork dart-local-scope.ts:99-100: a function value's column is at the name, a call's just past it.
#[test]
fn zit_column_at_or_just_past_the_name() {
    assert_eq!(name_column(" value", "value", 1), Some(1));
    assert_eq!(name_column("  value();", "value", 7), Some(2));
}

// Fork dart-local-scope.ts:91-94: columns count UTF-16 units; the answer is a byte offset.
#[test]
fn zit_utf16_column_maps_to_bytes() {
    assert_eq!(name_column("'😀' value()", "value", 10), Some(7));
}

// Fork dart-local-scope.ts:101-105: otherwise the nearest whole word, the first of two as near.
#[test]
fn zit_nearest_whole_word_otherwise() {
    assert_eq!(name_column("valueX value", "value", 0), Some(7));
    assert_eq!(name_column("value + value", "value", 6), Some(8));
    assert_eq!(name_column("value + value", "value", 4), Some(0));
}

// Fork dart-local-scope.ts:101,105: no whole word: none.
#[test]
fn zit_no_whole_word_is_none() {
    assert_eq!(name_column("values()", "value", 5), None);
}
