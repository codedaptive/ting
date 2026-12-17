// codechi:test zut
use super::match_delim::match_delim;

// Fork express.ts:23-37.
#[test]
fn zut_nested_delimiters_and_missing_close() {
    assert_eq!(match_delim("(a(b)c)", 0, b'(', b')'), Some(6));
    assert_eq!(match_delim("(a(b)", 0, b'(', b')'), None);
}

// Fork express.ts:23-37.
#[test]
fn zut_quoted_delimiters_and_escaped_quotes() {
    assert_eq!(match_delim("(')')", 0, b'(', b')'), Some(4));
    assert_eq!(match_delim("(\")\")", 0, b'(', b')'), Some(4));
    assert_eq!(match_delim("('\\')')", 0, b'(', b')'), Some(6));
    assert_eq!(match_delim("(`\\`)`)", 0, b'(', b')'), Some(6));
}

// Fork express.ts:23-37.
#[test]
fn zut_backtick_is_a_plain_quote_and_offsets_are_bytes() {
    assert_eq!(match_delim("(`x${)}y`)", 0, b'(', b')'), Some(9));
    assert_eq!(match_delim("('日本')", 0, b'(', b')'), Some(9));
}
