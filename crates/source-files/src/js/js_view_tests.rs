// codechi:test zit
use super::{is_js_space, js_regex, js_view};

#[test]
fn one_byte_per_utf16_unit() {
    let units: Vec<u16> = "a é🌿\u{a0}".encode_utf16().collect();
    let view = js_view(&units);
    assert_eq!(view.len(), units.len());
    assert_eq!(&view[..2], b"a ");
    assert!(view[2] > 0x7F && view[3] > 0x7F && view[4] > 0x7F);
}

#[test]
fn the_unicode_space_byte_is_whitespace_to_is_js_space_and_js_regex() {
    let units: Vec<u16> = "\u{2029}".encode_utf16().collect();
    let b = js_view(&units)[0];
    assert!(is_js_space(b));
    assert!(js_regex(r"^\s$", "").unwrap().is_match(&[b]));
    let other: Vec<u16> = "é".encode_utf16().collect();
    assert!(!js_regex(r"\s", "").unwrap().is_match(&js_view(&other)));
}
