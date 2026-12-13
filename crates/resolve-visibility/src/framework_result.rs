//! A name convention's chosen target with its framework confidence.
//! Callers supply convention-specific fork scores so these answers compete with imports and ordinary name matches.

use crate::pick_by_name_and_kind::pick_by_name_and_kind;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

pub fn framework_result(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    kinds: &[NodeKind],
    dirs: &[&str],
    confidence: f64,
) -> Option<ResolvedRef> {
    Some(ResolvedRef::new(
        r,
        &pick_by_name_and_kind(r, kinds, dirs, ctx)?,
        confidence,
        ResolvedBy::Framework,
    ))
}
