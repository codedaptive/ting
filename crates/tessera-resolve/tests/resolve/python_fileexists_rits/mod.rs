//! Fileexists, Python bare-call filtering and Python receiver outcomes across crates.
//! Four groups. The Python cases (call_shape, typed_receivers, attr_receivers) and fileexists' two TypeScript import cases
//! (`src/main.ts`) join real index_repo extraction, resolve and Store reads; fileexists' two tsconfig `extends`
//! cases join resolve-base and StoreContext over real config files.
//! Expected answers come from the request, not the current graph.

pub(crate) mod attr_receivers;
pub(crate) mod call_shape;
pub(crate) mod fileexists;
pub(crate) mod typed_receivers;

use crate::support::indexed_repo;

use ::shared_model::{Edge, EdgeKind, Node, NodeKind, ReferenceKind};
use ::store_location::database_path;
use ::store_handle::Store;
use indexed_repo::IndexedRepo;

fn indexed(label: &str, files: &[(&str, &str)]) -> (IndexedRepo, Store) {
    let repo = IndexedRepo::new(label, files);
    let store = Store::open_reader(&database_path(repo.root())).unwrap();
    (repo, store)
}

fn node(store: &Store, file: &str, name: &str) -> Node {
    let nodes: Vec<_> = store
        .nodes_by_file(file)
        .unwrap()
        .into_iter()
        .filter(|n| n.name == name && !matches!(n.kind, NodeKind::File | NodeKind::Import))
        .collect();
    assert_eq!(nodes.len(), 1, "one extracted {name} in {file}: {nodes:?}");
    nodes.into_iter().next().unwrap()
}

fn calls_at(store: &Store, file: &str, line: u32) -> Vec<(Edge, Node)> {
    store
        .nodes_by_file(file)
        .unwrap()
        .into_iter()
        .flat_map(|n| store.edges_out(&n.id, &[EdgeKind::Calls]).unwrap())
        .filter(|e| e.line == Some(line))
        .map(|e| {
            let target = store
                .node_by_id(&e.target)
                .unwrap()
                .expect("stored call target");
            (e, target)
        })
        .collect()
}

fn assert_call(store: &Store, file: &str, line: u32, target_file: &str, qualified: &str) {
    let calls = calls_at(store, file, line);
    let targets: Vec<_> = calls
        .iter()
        .map(|(_, n)| (n.file_path.as_str(), n.qualified_name.as_str()))
        .collect();
    assert_eq!(
        targets,
        [(target_file, qualified)],
        "{file}:{line}: {calls:?}"
    );
}

fn assert_method(store: &Store, file: &str, line: u32, target_file: &str, qualified: &str) {
    assert_call(store, file, line, target_file, qualified);
    let calls = calls_at(store, file, line);
    assert_eq!(calls[0].1.kind, NodeKind::Method);
    assert_eq!(
        calls[0]
            .0
            .metadata
            .as_ref()
            .and_then(|m| m.get("confidence"))
            .and_then(|v| v.as_f64()),
        Some(0.9),
        "{calls:?}"
    );
}

fn assert_unresolved(store: &Store, file: &str, line: u32, reference_name: &str) {
    assert!(
        calls_at(store, file, line).is_empty(),
        "no call edge at {file}:{line}"
    );
    let nodes = store.nodes_by_file(file).unwrap();
    let ids: Vec<_> = nodes.iter().map(|n| n.id.as_str()).collect();
    let pending = store
        .references_from_nodes(&ids, &[ReferenceKind::Edge(EdgeKind::Calls)])
        .unwrap();
    assert!(
        pending
            .iter()
            .any(|r| r.line == line && r.reference_name == reference_name),
        "extraction must supply unresolved {reference_name} at {file}:{line}: {pending:?}"
    );
}
