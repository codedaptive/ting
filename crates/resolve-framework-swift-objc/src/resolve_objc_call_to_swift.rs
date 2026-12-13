//! Resolve an Objective-C selector to the first explicitly exposed Swift method or function.
//! The fork's 0.6 confidence reflects a bridge-name guess rather than an exact in-language match.

use crate::declaration_source_window::declaration_source_window;
use crate::is_objc_exposed::is_objc_exposed;
use crate::swift_base_names_for_objc_selector::swift_base_names_for_objc_selector;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::NodeKind;

pub(crate) fn resolve_objc_call_to_swift(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let selector = r.reference_name.rsplit('.').next()?;
    if !selector.contains(':') {
        return None;
    }
    for candidate in swift_base_names_for_objc_selector(selector) {
        if let Some(target) = ctx.get_nodes_by_name(&candidate).into_iter().find(|node| {
            node.language == Language::Swift
                && matches!(node.kind, NodeKind::Method | NodeKind::Function)
                && is_objc_exposed(&declaration_source_window(node, ctx))
        }) {
            return Some(ResolvedRef::new(r, &target.id, 0.6, ResolvedBy::Framework));
        }
    }
    None
}
