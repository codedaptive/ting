use graph::graph::traversal::GraphTraverser;
use shared::Node;
use std::collections::HashSet;
use tool_support_project::IndexedProject;

pub(crate) fn select_explore_name_seeds(
    project: &IndexedProject,
    candidates: Vec<Node>,
    types: &[String],
) -> (Vec<Node>, HashSet<String>) {
    let in_named = |n: &Node| {
        types.iter().any(|t| n.file_path.to_lowercase().contains(t) || n.qualified_name.to_lowercase().contains(t))
    };
    if candidates.len() <= 3 {
        let traverser = GraphTraverser::new(project.graph());
        let counts = candidates.iter().map(|n| traverser.get_callers(&n.id, 1).len()).collect::<Vec<_>>();
        let max = counts.iter().copied().max().unwrap_or(1).max(1);
        let tier = candidates
            .iter()
            .enumerate()
            .filter(|(i, _)| *i == 0 || counts[*i] as f64 >= max as f64 * 0.25)
            .map(|(_, n)| n.id.clone())
            .collect::<HashSet<_>>();
        (candidates, tier)
    } else {
        let mut ctx = candidates.iter().filter(|n| in_named(n)).cloned().collect::<Vec<_>>();
        if ctx.is_empty() {
            ctx.extend(candidates.into_iter().take(1));
        } else {
            ctx.truncate(4);
        }
        let tier = ctx.iter().map(|n| n.id.clone()).collect();
        (ctx, tier)
    }
}
