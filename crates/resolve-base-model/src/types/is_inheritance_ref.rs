//! `is_inheritance_ref`: does this reference assert an inheritance or conformance relation?

use super::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;

/// True for `extends` and `implements` references.
pub fn is_inheritance_ref(r: &UnresolvedRef) -> bool {
    matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Extends) | ReferenceKind::Edge(EdgeKind::Implements)
    )
}
