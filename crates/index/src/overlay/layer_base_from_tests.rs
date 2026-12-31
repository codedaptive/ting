// codechi:test zut
use super::layer_base_from::layer_base_from;

#[test]
fn recorded_base_takes_precedence_over_indexed_head() {
    for (base, head, expected) in [
        (Some("base"), Some("head"), Some("base")),
        (None, Some("head"), Some("head")),
        (None, None, None),
        (Some(""), Some("head"), Some("")),
    ] {
        let actual = layer_base_from(base.map(String::from), head.map(String::from));
        assert_eq!(actual.as_deref(), expected, "{base:?} {head:?}");
    }
}
