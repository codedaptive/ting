// codechi:test zut
use super::lower_slice::lower_slice;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn lower_slice_lowercases_the_span() {
    assert_eq!(lower_slice(&units("xPROCEDUREy"), 1, 10), "procedure");
}

#[test]
fn lower_slice_maps_the_kelvin_sign_to_k_as_javascript_does() {
    // "pacKed".toLowerCase() === "packed" in JavaScript.
    assert_eq!(lower_slice(&units("PAC\u{212A}ED"), 0, 6), "packed");
}
