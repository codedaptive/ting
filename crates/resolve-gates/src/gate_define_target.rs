//! `gate_define_target`: a call never resolves to a `#define`.

use resolve_filters::is_define_constant;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::ReferenceKind;

/// The define branch of the fork's `gateTargetKind` (`src/resolution/index.ts:4378-4382`): a `calls` answer whose
/// target is a `#define` constant (`is_define_constant`) is dropped, in every language: a macro is a value, and one
/// defined in an unrelated file is not what `NAME(x)` expands to either. Every other answer passes unchanged.
pub fn gate_define_target(
    found: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let found = found?;
    let call = r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
    if call && ctx.get_node_by_id(&found.target_node_id).is_some_and(|t| is_define_constant(&t)) {
        return None;
    }
    Some(found)
}
