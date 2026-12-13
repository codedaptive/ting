//! Only `extends` and `implements` references are inheritance references.

use resolve_base_model::types::is_inheritance_ref;
use resolve_base_model::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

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
