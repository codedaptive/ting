//! Only a registered framework's call answer may cross code-family boundaries.

use resolve_base_model::context::ResolutionContext;
use resolve_visibility::gate_language_match;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::ReferenceKind;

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
