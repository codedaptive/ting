//! Seed each named definition, with the pinned overload and natural-language corroboration rules.
use crate::{
    explore_query_tokens, is_identifier_shaped_token, is_interface_owned_member, is_precise_token,
    is_seed_test_path, ExploreGather,
};
use graph::graph::reader::GraphReader;
use search::search::scoring::normalize_name_token;
use shared::{Node, NodeKind};
use std::collections::HashSet;
use tool_support_focus::in_focus;
use tool_support_lookup::find_all_symbols;
use tool_support_project::IndexedProject;
pub(crate) fn seed_explore_names(
    project: &IndexedProject,
    g: &mut ExploreGather,
    prefixes: Option<&[String]>,
) -> Result<(), String> {
    let tokens = explore_query_tokens(&g.match_query)?;
    let lower = tokens.iter().map(|s| s.to_lowercase()).collect::<HashSet<_>>();
    let project_names = project.project_name_tokens();
    let types = tokens
        .iter()
        .filter(|t| {
            t.len() >= 4
                && t.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                && t.as_bytes().iter().skip(1).take(3).all(u8::is_ascii_alphanumeric)
                && !project_names.is_some_and(|n| n.contains(&normalize_name_token(t)))
        })
        .map(|t| t.to_lowercase())
        .collect::<Vec<_>>();
    let callable = |kind| matches!(kind, NodeKind::Method | NodeKind::Function | NodeKind::Component);
    let seedable = |kind| callable(kind) || matches!(kind, NodeKind::Variable | NodeKind::Constant);
    let body = |n: &Node| n.end_line.saturating_sub(n.start_line);
    for token in tokens {
        let qualified = token.contains('.') || token.contains("::") || token.contains('/');
        let raw = if qualified {
            find_all_symbols(project, &token).nodes
        } else {
            project.graph().nodes_by_name(&token)
        };
        let inside = raw.iter().filter(|n| in_focus(&n.file_path, prefixes)).cloned().collect::<Vec<_>>();
        if is_precise_token(&token) {
            for n in &inside {
                if matches!(
                    n.kind,
                    NodeKind::Interface
                        | NodeKind::TypeAlias
                        | NodeKind::Enum
                        | NodeKind::EnumMember
                        | NodeKind::Namespace
                ) && n.name.to_lowercase() == token.to_lowercase()
                {
                    g.named_type_files.insert(n.file_path.clone());
                }
            }
        }
        let mut candidates = inside
            .into_iter()
            .filter(|n| seedable(n.kind) && !is_seed_test_path(&n.file_path))
            .collect::<Vec<_>>();
        candidates.sort_by(|a, b| (body(b) > 1).cmp(&(body(a) > 1)).then(body(b).cmp(&body(a))));
        if candidates.is_empty()
            && !qualified
            && token.as_bytes().windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase())
        {
            candidates = crate::explore_seed_substrings(project, &token, prefixes)?;
        }
        if raw.is_empty() && candidates.is_empty() && is_identifier_shaped_token(&token) {
            g.unresolved_names.push(token.clone());
        }
        if !is_precise_token(&token) {
            candidates.retain(|n| {
                let file_nodes = project.graph().nodes_by_file(&n.file_path);
                let interfaces = file_nodes.iter().filter(|n| n.kind == NodeKind::Interface).collect::<Vec<_>>();
                file_nodes
                    .iter()
                    .filter(|m| {
                        !matches!(m.kind, NodeKind::Property | NodeKind::Method)
                            || !interfaces.iter().any(|i| m.start_line >= i.start_line && m.end_line <= i.end_line)
                    })
                    .any(|m| {
                        m.name.to_lowercase() != token.to_lowercase() && lower.contains(&m.name.to_lowercase())
                    })
            });
        }
        let candidate_count = candidates.len();
        let (picks, tier) = crate::select_explore_name_seeds(project, candidates, &types);
        for n in picks {
            if qualified && candidate_count <= 3 && callable(n.kind) {
                g.exact_ids.insert(n.id.clone());
            }
            g.named_ids.insert(n.id.clone());
            if tier.contains(&n.id) && !is_interface_owned_member(project, &n) {
                if g.tier_ids.insert(n.id.clone()) {
                    g.tier_order.push(n.id.clone());
                }
            }
            g.subgraph.insert(n);
        }
    }
    Ok(())
}
