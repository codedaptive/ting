use super::*;

/// The groups the indexed `files` give, and the distinct cross-file (source, target) pairs of edges of every kind.
pub(super) fn cycles_and_pairs(label: &str, files: &[(&str, &str)]) -> (Vec<Vec<String>>, BTreeSet<(String, String)>) {
    let repo = IndexedRepo::new(label, files);
    let project = repo.project();
    let graph = project.graph();
    let file_of: std::collections::HashMap<String, String> = NodeKind::ALL
        .iter()
        .flat_map(|kind| graph.nodes_by_kind(*kind))
        .map(|node| (node.id, node.file_path))
        .collect();
    let ids: Vec<String> = file_of.keys().cloned().collect();
    let pairs = graph
        .outgoing_edges_from(&ids, &[])
        .into_iter()
        .filter_map(|edge| Some((file_of.get(&edge.source)?.clone(), file_of.get(&edge.target)?.clone())))
        .filter(|(source, target)| source != target)
        .collect();
    (GraphQueryManager::new(graph).find_circular_dependencies(), pairs)
}
