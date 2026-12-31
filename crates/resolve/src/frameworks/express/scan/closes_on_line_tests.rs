// codechi:test zut
use super::closes_on_line::closes_on_line;

// Fork express.ts:422-429.
#[test]
fn zut_finds_unescaped_closing_quote_on_same_line() {
    assert!(closes_on_line("'a\\'b'", 0));
    assert!(closes_on_line("x\"héllo\"", 1));
}

// Fork express.ts:422-429.
#[test]
fn zut_rejects_escaped_or_later_line_closing_quote() {
    assert!(!closes_on_line("'a\\'", 0));
    assert!(!closes_on_line("'a\n'", 0));
    assert!(!closes_on_line("'abc", 0));
}
