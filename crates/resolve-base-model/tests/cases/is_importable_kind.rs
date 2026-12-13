//! Members that live inside a type are never importable.

use resolve_base_model::types::is_importable_kind;
use ::shared_model::NodeKind::*;

#[test]
fn only_top_level_kinds_can_be_imported() {
    for kind in [Property, Field, Method, EnumMember, Parameter] {
        assert!(!is_importable_kind(kind), "{kind}");
    }
    for kind in [
        Class, Function, Variable, Constant, Module, Interface, TypeAlias, File,
    ] {
        assert!(is_importable_kind(kind), "{kind}");
    }
}
