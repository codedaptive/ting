use super::*;

pub(super) fn graph_rows(store: &Store) -> (Vec<String>, Vec<String>, Vec<String>) {
    let kinds: Vec<_> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind))
        .chain([ReferenceKind::FunctionRef]).collect();
    let (mut nodes, mut edges, mut references) = (Vec::new(), Vec::new(), Vec::new());
    for file in store.all_files().unwrap() {
        let file_nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<_> = file_nodes.iter().map(|node| node.id.as_str()).collect();
        edges.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        for id in ids {
            references.extend(store.references_from(id, &kinds).unwrap().into_iter()
                .map(|r| format!("{:?}", UnresolvedReference { row_id: None, ..r })));
        }
        nodes.extend(file_nodes.iter().map(|node| format!("{node:?}")));
    }
    nodes.sort();
    edges.sort();
    references.sort();
    (nodes, edges, references)
}

pub(super) fn reference_sites(rows: &[(UnresolvedReference, ::shared_model::Node)]) -> Vec<(String, String, u32, u32)> {
    rows.iter().map(|(reference, node)|
        (node.file_path.clone(), reference.reference_name.clone(), reference.line, reference.column)).collect()
}

pub(super) fn files(store: &Store) -> Vec<(String, String, ::shared_model::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}
