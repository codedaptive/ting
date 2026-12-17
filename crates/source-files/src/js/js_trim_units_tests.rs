// codechi:test zut
use super::js_trim_units;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn trims_ascii_and_unicode_spaces_and_keeps_the_rest() {
    assert_eq!(js_trim_units(&units("\u{feff} \t a b\r\n\u{2028}")), units("a b").as_slice());
    assert_eq!(js_trim_units(&units("é😀")), units("é😀").as_slice());
    assert!(js_trim_units(&units(" \u{a0} ")).is_empty());
}
