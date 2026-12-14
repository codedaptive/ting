//! Bounded, nameable source pointers retain the fork's candidate order.
use shared_model::NodeKind;
use tool_explore_rank::ExploreFileGroup;
pub(crate) fn explore_pointer_line(file: &ExploreFileGroup) -> String {
    let named =
        file.nodes.iter().filter(|n| !matches!(n.kind, NodeKind::Import | NodeKind::Export)).collect::<Vec<_>>();
    let pool = if named.is_empty() { file.nodes.iter().collect() } else { named };
    let mut symbols =
        pool.iter().take(6).map(|n| format!("{}:{}", n.name, n.start_line)).collect::<Vec<_>>().join(", ");
    if pool.len() > 6 {
        symbols.push_str(&format!(", +{} more", pool.len() - 6));
    }
    format!("- {}: {symbols}", file.path)
}
