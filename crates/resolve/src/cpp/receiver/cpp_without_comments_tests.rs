// codechi:test zut
//! `cpp_without_comments`: comments become one space; literals stay.

use super::cpp_without_comments::cpp_without_comments;

#[test]
fn zut_cpp_without_comments() {
    let mut failures = Vec::new();
    for (row, text, want) in [
        ("block and line comments", "a /* x */ b // y\nc", "a   b  \nc"),
        ("a comment opener in a literal", r#""//not" x"#, r#""//not" x"#),
        ("an unclosed block runs to the end", "a /* b", "a  "),
        ("a line comment at the end", "a // b", "a  "),
        ("no slash", "f(a, b)", "f(a, b)"),
    ] {
        let got = cpp_without_comments(text);
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
