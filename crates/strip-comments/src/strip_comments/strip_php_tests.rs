// codechi:test zut
//! PHP: `//`, `#` and `/* */` comments.

use super::strip_php::strip_php;

#[test]
fn all_three_comment_forms() {
    assert_eq!(
        strip_php("a // b\nc # d\ne /* f */ g"),
        "a     \nc    \ne         g"
    );
}

#[test]
fn markers_in_strings_stay() {
    let src = "x('// a', \"# b\", `/* c */`);";
    assert_eq!(strip_php(src), src);
}

#[test]
fn a_string_ends_at_a_newline() {
    assert_eq!(strip_php("'a\n# b"), "'a\n   ");
}
