// codechi:test zut
use super::python_return_annotation;

#[test]
fn captures_annotation_after_arrow() {
    for (signature, expected) in [
        ("() -> Alpha", Some("Alpha")),
        ("(self, x: int) ->   Optional[Beta]", Some("Optional[Beta]")),
        ("(x: Alpha)", None),
        ("() ->", None),
    ] {
        assert_eq!(python_return_annotation(signature), expected, "{signature}");
    }
}
