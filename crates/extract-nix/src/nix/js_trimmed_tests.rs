// codechi:test zut
use super::js_trimmed;

#[test]
fn trims_javascript_whitespace_including_bom_and_unicode_spaces() {
    assert_eq!(js_trimmed("\u{FEFF}\t a b \u{3000}\r\n"), "a b");
    assert_eq!(js_trimmed("  "), "");
}

#[test]
fn keeps_next_line_which_javascript_trim_does_not_remove() {
    assert_eq!(js_trimmed("\u{85}x\u{85}"), "\u{85}x\u{85}");
}
