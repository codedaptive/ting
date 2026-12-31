// codechi:test zut
use super::skip_js_space::skip_js_space;

// `\s*` as the fork's patterns read it (4fdda779 name-matcher.ts:14064-14066), by byte offset.

#[test]
fn zut_skips_a_run_of_blanks() {
    assert_eq!(skip_js_space("  \tx", 0), 3);
}

#[test]
fn zut_stays_where_no_blank_starts() {
    assert_eq!(skip_js_space("x ", 0), 0);
}

#[test]
fn zut_byte_order_mark_is_skipped_whole() {
    assert_eq!(skip_js_space("a\u{feff}b", 1), 4);
}

#[test]
fn zut_next_line_is_not_skipped() {
    assert_eq!(skip_js_space("a\u{85}b", 1), 1);
}

#[test]
fn zut_offset_inside_a_char_stays() {
    assert_eq!(skip_js_space("\u{e9} ", 1), 1);
}
