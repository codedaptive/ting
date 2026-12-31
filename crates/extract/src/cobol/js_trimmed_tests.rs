// codechi:test zut
use super::js_trimmed;

#[test]
fn zut_trims_what_javascript_trims() {
    assert_eq!(js_trimmed(" \t\r\nA B\u{a0}\u{feff}"), "A B");
    assert_eq!(js_trimmed("\u{85}A"), "\u{85}A");
    assert_eq!(js_trimmed("   "), "");
}
