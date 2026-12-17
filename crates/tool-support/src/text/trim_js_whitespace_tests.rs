// codechi:test zut
use super::trim_js_whitespace::trim_js_whitespace;

#[test]
fn trims_bom_and_js_spaces_but_not_nel() {
    assert_eq!(trim_js_whitespace("\u{feff}\u{a0}x\u{2029}"), "x");
    assert_eq!(trim_js_whitespace("\u{85}x\u{85}"), "\u{85}x\u{85}");
}
