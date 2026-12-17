// codechi:test zut
//! `blank_dart_literals` blanks comments and string text, byte by byte.

use super::blank_dart_literals::blank_dart_literals;

fn blanked(source: &str) -> String {
    String::from_utf8(blank_dart_literals(source)).unwrap()
}

// Fork dart-local-scope.ts:573-589: a string's text and a line comment are blanked, the quotes kept.
#[test]
fn zut_string_text_and_line_comment_are_blanked() {
    assert_eq!(blanked("a = 'x;y'; // c\nb"), "a = '   ';     \nb");
}

// Fork dart-local-scope.ts:566-572,608-619: an interpolation's code stays, its `${` and `}` are blanked.
#[test]
fn zut_interpolation_code_stays() {
    assert_eq!(blanked("'a${f(x)}b'"), "'   f(x)  '");
}

// Fork dart-local-scope.ts:561,622: a raw string has no escapes or interpolation.
#[test]
fn zut_raw_string_is_all_text() {
    assert_eq!(blanked(r"r'\n$x' y"), "r'    ' y");
}

// Fork dart-local-scope.ts:590-606: block comments nest.
#[test]
fn zut_nested_block_comment_is_blanked() {
    assert_eq!(blanked("a /* b /* c */ d */ e"), "a                   e");
}

// Fork dart-local-scope.ts:546,573-578: newlines are kept, and a one-quote string ends at its line's end.
#[test]
fn zut_newlines_kept_and_single_quote_ends_at_line_end() {
    assert_eq!(blanked("'''a\nb''' x"), "''' \n ''' x");
    assert_eq!(blanked("'abc\nx"), "'   \nx");
}

// A non-ASCII character in a string is blanked byte by byte; a byte-order mark outside one is a blank too.
#[test]
fn zut_non_ascii_text_is_blanked_per_byte() {
    assert_eq!(blanked("'é' x"), "'  ' x");
    assert_eq!(blanked("\u{feff}class A {}"), "   class A {}");
}
