//! Only `extends` and `implements` references are inheritance references.

use resolve_base_model::types::is_inheritance_ref;
use resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;

fn of_kind(kind: ReferenceKind) -> bool {
    is_inheritance_ref(&uref("a", "B", kind, "a.ts", Language::Typescript, 1))
}

#[test]
fn only_extends_and_implements_are_inheritance() {
    assert!(of_kind(EdgeKind::Extends.into()));
    assert!(of_kind(EdgeKind::Implements.into()));
    assert!(!of_kind(EdgeKind::Calls.into()));
    assert!(!of_kind(EdgeKind::Imports.into()));
    assert!(!of_kind(ReferenceKind::FunctionRef));
}
