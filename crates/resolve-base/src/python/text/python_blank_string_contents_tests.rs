// codechi:test zut
use super::python_blank_string_contents;

// Fork name-matcher.ts:28074-28086.
#[test]
fn zut_blank_string_contents_leaves_code_and_quotes() {
    assert_eq!(python_blank_string_contents("log('return x')"), "log('        ')");
    assert_eq!(python_blank_string_contents("x = \"a=b\""), "x = \"   \"");
}

#[test]
fn zut_blank_string_contents_open_quote_blanks_rest() {
    assert_eq!(python_blank_string_contents("x = 'abc"), "x = '   ");
}
