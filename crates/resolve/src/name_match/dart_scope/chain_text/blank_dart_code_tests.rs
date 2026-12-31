// codechi:test zut
use super::blank_dart_code;

#[test]
fn zut_blank_line_comment_preserves_newline() {
    assert_eq!(blank_dart_code("a // hi\nb"), "a      \nb");
}

#[test]
fn zut_blank_nested_block_comment_preserves_newline() {
    assert_eq!(blank_dart_code("a/*x/*y*/z\n*/b"), "a         \n  b");
}

#[test]
fn zut_blank_single_and_double_quoted_strings() {
    assert_eq!(blank_dart_code("'abc' \"def\""), "'   ' \"   \"");
}

#[test]
fn zut_blank_triple_quoted_strings_preserves_lines() {
    assert_eq!(blank_dart_code("'''a\nb''' \"\"\"xy\"\"\""), "''' \n ''' \"\"\"  \"\"\"");
}

#[test]
fn zut_blank_raw_string_does_not_interpolate() {
    assert_eq!(blank_dart_code("r'${x}'"), "r'    '");
}

#[test]
fn zut_blank_escaped_quote_without_ending_literal() {
    assert_eq!(blank_dart_code("'a\\'b' x"), "'    ' x");
}

#[test]
fn zut_blank_keeps_interpolation_code_and_nested_braces() {
    assert_eq!(blank_dart_code("'x${f({a: 1}).b}y'"), "'   f({a: 1}).b  '");
}

#[test]
fn zut_blank_multibyte_string_content_keeps_byte_offsets() {
    assert_eq!(blank_dart_code("'é' x"), "'  ' x");
}
