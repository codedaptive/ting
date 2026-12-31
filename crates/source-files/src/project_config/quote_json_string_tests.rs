// codechi:test zut
use super::quote_json_string::quote_json_string;

#[test]
fn quotes_controls_and_lone_units_but_emits_surrogate_pairs_as_unicode() {
    assert_eq!(quote_json_string(&[0xd800, 0x61, 0xdc00, 0xd83d, 0xde00]), "\"\\ud800a\\udc00😀\"");
    assert_eq!(quote_json_string(&[0, 8, 9, 10, 12, 13, 31, 34, 92]), r#""\u0000\b\t\n\f\r\u001f\"\\""#);
    assert_eq!(quote_json_string(&"é/\u{2028}".encode_utf16().collect::<Vec<_>>()), "\"é/\u{2028}\"");
}
