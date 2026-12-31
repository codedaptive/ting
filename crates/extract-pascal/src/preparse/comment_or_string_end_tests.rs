// codechi:test zut
use super::comment_or_string_end::comment_or_string_end;

fn end(s: &str, i: usize) -> Option<usize> {
    comment_or_string_end(&s.encode_utf16().collect::<Vec<u16>>(), i)
}

#[test]
fn brace_comment_ends_after_its_brace_or_at_the_end() {
    assert_eq!(end("{$IFDEF X} a", 0), Some(10));
    assert_eq!(end("{ open", 0), Some(6));
}

#[test]
fn paren_star_comment_ends_after_its_close() {
    assert_eq!(end("(* a *) b", 0), Some(7));
    assert_eq!(end("(*)", 0), Some(3));
    assert_eq!(end("( a", 0), None);
}

#[test]
fn line_comment_ends_before_its_line_feed() {
    assert_eq!(end("// a\nb", 0), Some(4));
    assert_eq!(end("// a", 0), Some(4));
    assert_eq!(end("/ a", 0), None);
}

#[test]
fn string_takes_doubled_quotes_and_stops_at_a_line_feed() {
    assert_eq!(end("'a''b' c", 0), Some(6));
    assert_eq!(end("'ab\ncd'", 0), Some(3));
    assert_eq!(end("'ab", 0), Some(3));
}

#[test]
fn string_offsets_are_utf16_units() {
    assert_eq!(end("'😀' x", 0), Some(4));
}

#[test]
fn nothing_else_starts_one() {
    assert_eq!(end("abc", 0), None);
    assert_eq!(end("abc", 3), None);
}
