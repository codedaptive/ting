// codechi:test zut
use super::js_trimmed;

#[test]
fn trims_javascript_whitespace_including_the_byte_order_mark() {
    assert_eq!(js_trimmed("\u{FEFF}\t import \"a.sol\";\r\n"), "import \"a.sol\";");
}

#[test]
fn keeps_next_line_which_javascript_does_not_trim() {
    assert_eq!(js_trimmed("\u{85}x\u{85}"), "\u{85}x\u{85}");
}
