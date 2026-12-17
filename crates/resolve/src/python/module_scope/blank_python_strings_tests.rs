// codechi:test zut
use super::blank_python_strings;

// Fork name-matcher.ts:1249-1250: strings retain quotes and length but hide contents.
#[test]
fn zut_blank_strings_preserves_non_string_code() {
    assert_eq!(blank_python_strings("setattr(obj, 'x', \"a\\\"b\")"), "setattr(obj, ' ', \"    \")");
}

// Fork name-matcher.ts:1250: a quote with no closing quote on its line opens no string.
#[test]
fn zut_blank_strings_stop_at_line_end() {
    assert_eq!(blank_python_strings("x = 'a\ny = 'b'"), "x = 'a\ny = ' '");
}
