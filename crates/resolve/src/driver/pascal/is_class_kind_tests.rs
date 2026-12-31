// codechi:test zut
use super::is_class_kind;
use ::shared::NodeKind;

#[test]
fn zut_is_class_kind() {
    let rows = [
        (NodeKind::Class, true),
        (NodeKind::Struct, true),
        (NodeKind::Interface, true),
        (NodeKind::Enum, false),
        (NodeKind::TypeAlias, false),
        (NodeKind::Method, false),
    ];
    for (kind, expected) in rows {
        assert_eq!(is_class_kind(kind), expected, "{kind:?}");
    }
}
