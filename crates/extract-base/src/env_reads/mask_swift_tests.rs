// codechi:test zut
use super::mask_swift::mask_swift;

#[test]
fn mask_swift_cases() {
    for (text, expected) in [
        (r##"#"a\#(f("x"))b"#"##, r##"#" \#(f(" ")) "#"##),
        (r#""a\(x)b""#, r#"" \(x) ""#),
        ("\"\"\"a\nb\"\"\"", "\"\"\" \n \"\"\""),
    ] {
        assert_eq!(mask_swift(text), expected, "{text:?}");
    }
}
