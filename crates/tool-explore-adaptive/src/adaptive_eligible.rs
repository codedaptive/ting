//! Admit redundant siblings or oversize multi-body spine files; anchors bypass adaptation, and the oversize exception precedes unique-name protection.
use crate::{collect_adaptive_roles, is_oversize_spine_file, AdaptiveRoles};
use tool_explore_budget::{FileBudget, RenderContext};
use tool_explore_rank::ExploreFileGroup;
use tool_explore_source::SourceView;
pub(crate) fn adaptive_eligible<'a>(
    ctx: &'a RenderContext<'_>,
    group: &ExploreFileGroup,
    raw: &SourceView<'_>,
    budget: &FileBudget,
) -> Option<AdaptiveRoles<'a>> {
    if !ctx.adaptive || ctx.flow.chain.is_empty() || ctx.gather.anchor_spans.contains_key(&group.path) {
        return None;
    }
    let roles = collect_adaptive_roles(ctx, group);
    let has_spine = group.nodes.iter().any(|n| roles.spine.contains(n.id.as_str()));
    let spared = group.nodes.iter().any(|n| ctx.flow.unique_ids.contains(&n.id)) && !roles.defines;
    if is_oversize_spine_file(ctx, group, raw, budget, &roles, has_spine) {
        return Some(roles);
    }
    if has_spine {
        return None;
    }
    if !roles.sibling {
        return None;
    }
    if spared {
        return None;
    }
    Some(roles)
}
