// codechi:test zit
//! JSDoc line prefixes and comment handling in specifier lists.

use super::clean_specifier_list::clean_specifier_list;
use super::without_jsdoc_prefixes::without_jsdoc_prefixes;

#[test]
fn line_prefixes_are_removed_but_a_comment_close_is_not() {
    assert_eq!(without_jsdoc_prefixes("\n * A,\n * B\n "), "\n A,\n B\n ");
    assert_eq!(without_jsdoc_prefixes("A\n  */"), "A\n  */");
    assert_eq!(without_jsdoc_prefixes("a * b"), "a * b");
}

#[test]
fn comments_in_a_list_are_stripped_only_when_it_has_a_slash() {
    assert_eq!(clean_specifier_list("a, b"), "a, b");
    assert_eq!(clean_specifier_list("a /* x, y */, b // z"), "a  , b ");
}
