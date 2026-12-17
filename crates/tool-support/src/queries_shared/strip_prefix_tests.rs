// codechi:test zut
use super::strip_prefix::strip_prefix;

#[test]
fn removes_prefix_and_unquoted_tab_suffix_without_losing_spaces() {
    assert_eq!(strip_prefix("b/a name.ts\tstamp"), "a name.ts");
    assert_eq!(strip_prefix("other/path"), "other/path");
}

#[test]
fn decodes_quoted_headers_and_drops_the_suffix() {
    assert_eq!(strip_prefix("\"b/caf\\303\\251.ts\"\tstamp"), "café.ts");
    assert_eq!(strip_prefix("\"b/a\\tb.ts\""), "a\tb.ts");
}

#[test]
fn invalid_quoted_header_falls_back_to_raw() {
    assert_eq!(strip_prefix("\"b/bad\\q\"\tsuffix"), "\"b/bad\\q\"\tsuffix");
}
