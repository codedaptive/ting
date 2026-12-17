// codechi:test zut
//! `kind_bonus`: the fork's `kindBonus` table (query-utils.ts:483-510).

use ::shared::NodeKind;
use crate::search::scoring::kind_bonus;

#[test]
fn gives_the_fork_bonus_for_every_kind() {
    let expected = [
        (NodeKind::Function, 10),
        (NodeKind::Method, 10),
        (NodeKind::Interface, 9),
        (NodeKind::Trait, 9),
        (NodeKind::Route, 9),
        (NodeKind::Protocol, 9),
        (NodeKind::Class, 8),
        (NodeKind::Component, 8),
        (NodeKind::TypeAlias, 6),
        (NodeKind::Struct, 6),
        (NodeKind::Union, 6),
        (NodeKind::Enum, 5),
        (NodeKind::Module, 4),
        (NodeKind::Namespace, 4),
        (NodeKind::Property, 3),
        (NodeKind::Field, 3),
        (NodeKind::Constant, 3),
        (NodeKind::EnumMember, 3),
        (NodeKind::Variable, 2),
        (NodeKind::Import, 1),
        (NodeKind::Export, 1),
        (NodeKind::Parameter, 0),
        (NodeKind::File, 0),
    ];
    assert_eq!(expected.len(), NodeKind::ALL.len());
    for (kind, bonus) in expected {
        assert_eq!(kind_bonus(kind), bonus, "{kind}");
    }
}
