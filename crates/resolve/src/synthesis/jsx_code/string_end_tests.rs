// codechi:test zut
use super::string_end::string_end;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn finds_the_matching_quote() {
    // 4fdda779 jsx-code.ts:99-102: only the opening quote closes the string.
    assert_eq!(string_end(&chars("'ab'"), 0), Some(3));
    assert_eq!(string_end(&chars("\"a'b\""), 0), Some(4));
}

#[test]
fn an_escape_skips_the_next_char_or_a_crlf() {
    // 4fdda779 jsx-code.ts:103: `\'` skips one, `\` CR LF skips both.
    assert_eq!(string_end(&chars("'a\\'b'"), 0), Some(5));
    assert_eq!(string_end(&chars("'a\\\r\nb'"), 0), Some(6));
}

#[test]
fn none_at_a_line_break_or_the_end() {
    // 4fdda779 jsx-code.ts:104, 106
    assert_eq!(string_end(&chars("'a\nb'"), 0), None);
    assert_eq!(string_end(&chars("'ab"), 0), None);
}
