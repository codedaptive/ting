// codechi:test zut
use super::rust_code_braces::rust_code_braces;

#[test]
fn braces_in_strings_raw_strings_and_char_literals_are_no_code() {
    let text = "fn f() { let s = \"{\\\"}\"; let r = r#\"}\"#; let c = '{'; let e = '\\''; }";
    let braces = rust_code_braces(text);
    assert_eq!(braces.len(), 2);
    assert_eq!(text.as_bytes()[braces[1]], b'}');
    assert_eq!(braces[1], text.len() - 1);
}

#[test]
fn a_lifetime_is_no_char_literal() {
    assert_eq!(rust_code_braces("impl<'a> X<'a> { }"), [15, 17]);
    assert_eq!(rust_code_braces("let s = br\"{\"; {"), [15]);
}
