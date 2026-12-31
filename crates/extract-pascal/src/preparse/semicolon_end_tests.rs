// codechi:test zut
use super::semicolon_end::semicolon_end;

fn end(s: &str, i: usize, max: usize) -> Option<usize> {
    semicolon_end(&s.encode_utf16().collect::<Vec<u16>>(), i, max)
}

#[test]
fn semicolon_end_skips_nested_strings_and_comments() {
    assert_eq!(end("a(;)[;]';'{;}b;c", 0, 500), Some(15));
}

#[test]
fn semicolon_end_takes_one_after_an_unbalanced_close() {
    assert_eq!(end(") ;", 0, 500), Some(3));
}

#[test]
fn semicolon_end_needs_the_semicolon_inside_the_limit() {
    assert_eq!(end("abc;", 0, 4), Some(4));
    assert_eq!(end("abc;", 0, 3), None);
    assert_eq!(end("abc", 0, 500), None);
}
