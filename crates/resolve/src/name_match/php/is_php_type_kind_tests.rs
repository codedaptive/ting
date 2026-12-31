// codechi:test zut
//! Which node kinds declare a PHP type (fork `name-matcher.ts:9174`).

use super::is_php_type_kind::is_php_type_kind;
use ::shared::NodeKind;

#[test]
fn class_trait_interface_and_enum_are_php_types() {
    let rows = [
        (NodeKind::Class, true),
        (NodeKind::Trait, true),
        (NodeKind::Interface, true),
        (NodeKind::Enum, true),
        (NodeKind::Struct, false),
        (NodeKind::Method, false),
        (NodeKind::Function, false),
    ];
    for (kind, expected) in rows {
        assert_eq!(is_php_type_kind(kind), expected, "{kind:?}");
    }
}
