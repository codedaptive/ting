// codechi:test zut
use super::python_is_self_annotation;

#[test]
fn recognizes_self_annotations() {
    for (annotation, expected) in [
        ("Self", true),
        ("typing.Self", true),
        ("typing_extensions.Self", true),
        (" Self ", true),
        ("Selfish", false),
        ("Alpha", false),
    ] {
        assert_eq!(python_is_self_annotation(annotation), expected, "{annotation:?}");
    }
}
