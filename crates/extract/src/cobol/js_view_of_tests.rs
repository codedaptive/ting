// codechi:test zut
use super::js_view_of;

#[test]
fn zut_one_byte_per_utf16_unit() {
    // `é` is one unit, `😀` two; a non-ASCII non-space unit reads as 0xFF, a non-ASCII space as 0xA0.
    assert_eq!(js_view_of("Aé😀\u{3000}"), [b'A', 0xFF, 0xFF, 0xFF, 0xA0]);
}
