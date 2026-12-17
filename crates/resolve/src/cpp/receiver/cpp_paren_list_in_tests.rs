// codechi:test zut
//! `cpp_paren_list_in`: the balanced list after a whole-word name.

use super::cpp_paren_list_in::cpp_paren_list_in;

#[test]
fn zut_cpp_paren_list_in() {
    let mut failures = Vec::new();
    for (row, text, column, name, want) in [
        ("nested parentheses", "foo(a, (b))", 0, "foo", Some("a, (b)")),
        ("template arguments and spaces before the list", "x.parse_args<int> (y)", 0, "parse_args", Some("y")),
        ("a longer word is skipped", "myfoo(1) foo(2)", 0, "foo", Some("2")),
        ("the search starts at the column", "foo(1) foo(2)", 1, "foo", Some("2")),
        ("a word before the column does not count", "xfoo(1)", 1, "foo", Some("1")),
        ("no list follows", "foo bar", 0, "foo", None),
        ("the list never closes", "foo(a", 0, "foo", None),
        ("a non-word name needs a word before it", "a ~X(1)", 0, "~X", None),
        ("a non-word name after a word", "a~X(1)", 0, "~X", Some("1")),
    ] {
        let got = cpp_paren_list_in(text, column, name);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
