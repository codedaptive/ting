// codechi:test zut
use super::mask_js::mask_js;

#[test]
fn mask_js_cases() {
    for (text, expected) in [
        ("`a${{x:`b${y}`}}z`", "` ${{x:` ${y}`}} `"),
        (r"`\${x}`", "`     `"),
        ("'é\nx", "'  \nx"),
        (r"x = /['/`]\//g", "x = /       /g"),
        ("x = /abc\ny", "x = /abc\ny"),
        ("x / y / z", "x / y / z"),
    ] {
        assert_eq!(mask_js(text), expected, "{text:?}");
    }
}
