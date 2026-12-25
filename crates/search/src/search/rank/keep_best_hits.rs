use super::SearchResult;
use ::shared::Node;

pub(super) fn keep_best_hits(results: &mut Vec<SearchResult>, kept: usize) {
    results.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| tie_key(&a.node).cmp(&tie_key(&b.node)))
    });
    results.truncate(kept);
}

fn tie_key(node: &Node) -> impl Ord + '_ {
    (
        &node.file_path,
        node.start_line,
        &node.name,
        node.kind,
        &node.qualified_name,
        node.start_column,
        node.end_line,
        node.end_column,
    )
}
