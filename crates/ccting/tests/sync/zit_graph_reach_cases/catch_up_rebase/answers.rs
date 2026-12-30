use ::shared::{EdgeKind, Node, ReferenceKind, UnresolvedReference};
use ::store::Store;

pub(super) fn node(store: &Store, path: &str, name: &str, start_line: u32) -> Node {
    let matches: Vec<_> = store.nodes_by_file(path).unwrap().into_iter()
        .filter(|node| node.name == name && node.start_line == start_line)
        .collect();
    assert_eq!(matches.len(), 1, "node {path}:{start_line} {name}: {matches:?}");
    matches.into_iter().next().unwrap()
}

pub(super) fn assert_calls(store: &Store, caller: &Node, targets: &[(&Node, u32)]) {
    let mut actual: Vec<_> = store.edges_out_of(&[caller.id.as_str()], &[EdgeKind::Calls]).unwrap()
        .into_iter().map(|edge| (edge.source, edge.target, edge.line)).collect();
    let mut expected: Vec<_> = targets.iter()
        .map(|(target, line)| (caller.id.clone(), target.id.clone(), Some(*line))).collect();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected, "calls from {}:{} {}", caller.file_path, caller.start_line, caller.name);
}

pub(super) fn parked(store: &Store, caller: &Node) -> Vec<UnresolvedReference> {
    store.references_from_nodes(&[caller.id.as_str()], &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap()
}
