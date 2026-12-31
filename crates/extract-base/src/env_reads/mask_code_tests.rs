// codechi:test zut
use super::mask_code::mask_code;

#[test]
fn comment_boundaries() {
    for (text, nested, expected) in [
        ("a/*/*x*/y*/z", true, "a          z"),
        ("a/*/*x*/y*/z", false, "a       y*/z"),
        ("//é\r\nx", false, "    \r\nx"),
    ] {
        assert_eq!(mask_code(text, b'/', nested, |_| None), expected, "{text:?}");
    }
}
