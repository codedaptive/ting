// codechi:test zut
use super::is_data_kind;
use ::shared::NodeKind;

#[test]
fn zut_is_data_kind() {
    let rows = [
        (NodeKind::Field, true),
        (NodeKind::Property, true),
        (NodeKind::Variable, true),
        (NodeKind::Constant, true),
        (NodeKind::EnumMember, true),
        (NodeKind::Method, false),
        (NodeKind::Function, false),
        (NodeKind::Class, false),
        (NodeKind::TypeAlias, false),
    ];
    for (kind, expected) in rows {
        assert_eq!(is_data_kind(kind), expected, "{kind:?}");
    }
}
