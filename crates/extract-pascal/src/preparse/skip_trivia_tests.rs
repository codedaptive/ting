// codechi:test zut
use super::skip_trivia::skip_trivia;

fn skip(s: &str, i: usize) -> usize {
    skip_trivia(&s.encode_utf16().collect::<Vec<u16>>(), i)
}

#[test]
fn skip_trivia_passes_whitespace_and_every_comment_kind() {
    assert_eq!(skip(" \t{a}(*b*)// c\r\n x", 0), 17);
}

#[test]
fn skip_trivia_stops_at_a_string_or_code() {
    assert_eq!(skip("  'a'", 0), 2);
    assert_eq!(skip("x", 0), 0);
}

#[test]
fn skip_trivia_runs_to_the_end_of_an_unclosed_comment() {
    assert_eq!(skip(" { open", 0), 7);
}
