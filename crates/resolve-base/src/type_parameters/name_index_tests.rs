// codechi:test zut
//! Where a declared name stands in its head.

use super::name_index::name_index;

#[test]
fn whole_words_only() {
    assert_eq!(name_index("fn max(a: i32)", "max"), Some(3));
    assert_eq!(name_index("fn maximum(max: i32)", "max"), Some(11));
    assert_eq!(name_index("fn maximum()", "max"), None);
    assert_eq!(name_index("let a_max = $max;", "max"), None);
}

#[test]
fn an_operator_name_is_found_by_plain_search() {
    assert_eq!(name_index("def |+|[A](x: A)", "|+|"), Some(4));
    assert_eq!(name_index("def *[B](b: B)", "*"), Some(4));
}

#[test]
fn an_empty_name_is_nowhere() {
    assert_eq!(name_index("anything", ""), None);
}

#[test]
fn a_non_ascii_neighbour_is_not_a_word_character() {
    // As in the fork's `[\w$]`: only ASCII letters, digits, `_` and `$` are word characters.
    assert_eq!(name_index("éfoo foo", "foo"), Some(2));
    assert_eq!(name_index("é foo", "foo"), Some(3));
}
