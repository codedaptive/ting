//! `is_prerequisite`: the reference kinds resolved before every other.

use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// `imports`, `extends` and `implements` resolve first: a dependent reference (a call) reads the edges they make
/// (fork `isPrerequisite`).
pub fn is_prerequisite(r: &UnresolvedRef) -> bool {
    matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
    )
}
