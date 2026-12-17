// codechi:test zut
//! Members that live inside a type are never importable.

use super::is_importable_kind;
use ::shared::NodeKind::*;

#[test]
fn members_are_not_importable() {
    for kind in [Property, Field, Method, EnumMember, Parameter] {
        assert!(!is_importable_kind(kind), "{kind}");
    }
}

#[test]
fn top_level_kinds_are_importable() {
    for kind in [
        Class, Function, Variable, Constant, Module, Interface, TypeAlias, File,
    ] {
        assert!(is_importable_kind(kind), "{kind}");
    }
}
