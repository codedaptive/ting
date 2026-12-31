// codechi:test zut
use super::mask_python::mask_python;

#[test]
fn mask_python_cases() {
    for (text, expected) in [
        ("Fr'a{x}b'", "Fr' {x} '"),
        ("f'{{x}}'", "f'     '"),
        ("r\"\"\"a\nb\"\"\"", "r\"\"\" \n \"\"\""),
        ("'x\ny #z", "' \ny   "),
    ] {
        assert_eq!(mask_python(text), expected, "{text:?}");
    }
}
