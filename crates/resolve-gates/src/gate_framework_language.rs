//! Only a registered framework's call answer may cross code-family boundaries.

use ::resolve_base::context::ResolutionContext;
use resolve_visibility::gate_language_match;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

pub fn gate_framework_language(
    found: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) {
        return found;
    }
    gate_language_match(found, r, ctx)
}
