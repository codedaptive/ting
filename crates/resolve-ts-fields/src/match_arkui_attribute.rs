//! `match_arkui_attribute`: resolve an ArkTS chained UI attribute (`.cardStyle`) to its decorated helper.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Language, Node, NodeKind};

/// The decorators that make an ArkTS function an attribute helper (fork `ARKUI_ATTRIBUTE_DECORATORS`,
/// `name-matcher.ts:32220-32221`).
const ARKUI_ATTRIBUTE_DECORATORS: [&str; 4] = ["Extend", "Styles", "AnimatableExtend", "Builder"];

fn is_attribute_helper(n: &Node) -> bool {
    n.language == Language::Arkts
        && n.kind == NodeKind::Function
        && n.decorators
            .as_ref()
            .is_some_and(|ds| ds.iter().any(|d| ARKUI_ATTRIBUTE_DECORATORS.contains(&d.as_str())))
}

/// `None` when the reference is not an ArkTS name written with a leading dot; otherwise the reference is owned here
/// and never falls through to other matching (fork `name-matcher.ts:32633-32663`): `Some` of the one ArkTS function of
/// that name carrying an attribute-helper decorator, or `Some(None)` when there is none or several. The fork's
/// `preferCallSiteFile` (:15380-15389) only reorders, so its `chosen.length !== 1` (:32656) is `candidates.len() != 1`.
pub(crate) fn match_arkui_attribute(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Arkts {
        return None;
    }
    let base = r.reference_name.strip_prefix('.')?;
    let candidates: Vec<Node> = ctx
        .get_nodes_by_name(base)
        .into_iter()
        .filter(is_attribute_helper)
        .collect();
    let [chosen] = candidates.as_slice() else {
        return Some(None);
    };
    Some(Some(ResolvedRef {
        original: r.clone(),
        target_node_id: chosen.id.clone(),
        confidence: 0.85,
        resolved_by: ResolvedBy::ExactMatch,
        edge_kind: None,
        metadata: None,
        by_name: false,
        also_targets: vec![],
    }))
}
