//! `gate_language_match`: reject a result whose target crosses a code-family boundary.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::crosses_code_boundary;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// Drops the chosen result when its target's language crosses a code-family boundary with the reference's (a TS call
/// bound to a Python function). It never picks a replacement. The fork keeps a crossing result when it finds bridge
/// evidence (an FFI declaration, an Expo native module); that is per-language work, so here no crossing has evidence.
pub fn gate_language_match(
    result: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let result = result?;
    let crosses = match ctx.get_node_by_id(&result.target_node_id) {
        Some(target) => crosses_code_boundary(r.language, target.language),
        None => false,
    };
    (!crosses).then_some(result)
}
