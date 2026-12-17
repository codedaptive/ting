// codechi:test zut
//! `bounded_edit_distance`: the fork's `__tests__/search-query-parser.test.ts` (boundedEditDistance).

use crate::search::query::bounded_edit_distance;

#[test]
fn returns_0_for_identical_strings() {
    assert_eq!(bounded_edit_distance("user", "user", 2), 0);
}

#[test]
fn returns_1_for_a_single_edit() {
    assert_eq!(bounded_edit_distance("user", "usar", 2), 1);
    assert_eq!(bounded_edit_distance("user", "users", 2), 1);
    assert_eq!(bounded_edit_distance("users", "user", 2), 1);
}

#[test]
fn returns_2_for_two_edits() {
    assert_eq!(bounded_edit_distance("confg", "configX", 2), 2);
}

#[test]
fn returns_max_dist_plus_1_when_distance_exceeds_budget() {
    assert_eq!(bounded_edit_distance("foo", "completely-different", 2), 3);
    assert_eq!(bounded_edit_distance("a", "aaaaaaa", 2), 3);
    assert_eq!(bounded_edit_distance("aaaaa", "bbbbb", 2), 3);
}

#[test]
fn handles_empty_inputs() {
    assert_eq!(bounded_edit_distance("", "", 2), 0);
    assert_eq!(bounded_edit_distance("a", "", 2), 1);
    assert_eq!(bounded_edit_distance("", "abc", 2), 3);
}

#[test]
fn is_case_sensitive() {
    assert_eq!(bounded_edit_distance("Foo", "foo", 2), 1);
}

#[test]
fn counts_utf16_code_units_as_the_fork_does() {
    // charCodeAt compares code units: an astral character is two of them.
    assert_eq!(bounded_edit_distance("a😀", "ab", 2), 2);
    assert_eq!(bounded_edit_distance("é", "e", 1), 1);
}
