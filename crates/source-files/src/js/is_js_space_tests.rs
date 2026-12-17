// codechi:test zit
use super::{is_js_space, js_view};

#[test]
fn matches_the_ascii_spaces_and_the_view_byte_of_the_unicode_spaces() {
    for b in [b'\t', b'\n', 0x0B, 0x0C, b'\r', b' '] {
        assert!(is_js_space(b), "{b}");
    }
    for c in ['\u{a0}', '\u{2028}', '\u{feff}', '\u{3000}'] {
        let units: Vec<u16> = c.to_string().encode_utf16().collect();
        assert!(is_js_space(js_view(&units)[0]), "{c:?}");
    }
    for c in ['é', 'x', '_', '0'] {
        let units: Vec<u16> = c.to_string().encode_utf16().collect();
        assert!(!is_js_space(js_view(&units)[0]), "{c:?}");
    }
}
