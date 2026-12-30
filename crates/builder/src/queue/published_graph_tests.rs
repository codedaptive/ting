// codechi:test zut
use std::path::PathBuf;

use crate::queue::published_graph;
use crate::GraphKey;
use ::store::identity::{graph_identity, GraphIdentityFields};
use ::store::registry::{GraphRecord, RegistryState, StoreState};
use ::store::schema::STORE_SCHEMA_VERSION;

const REPO: &str = "/repo/.git";

fn identity(commit: &str, parent: Option<&str>, scope: &str, outside: &str) -> String {
    graph_identity(&GraphIdentityFields {
        store_format: STORE_SCHEMA_VERSION,
        extraction_version: ::index::EXTRACTION_VERSION,
        repository: REPO.into(),
        commit: commit.into(),
        scope_digest: scope.into(),
        parent: parent.map(str::to_string),
        outside_inputs_digest: outside.into(),
    })
}

fn graph(graph_id: i64, commit: &str, parent: Option<&str>, scope: &str, outside: &str, state: StoreState) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id,
        identity: Some(identity(commit, parent, scope, outside)),
        repository: REPO.into(),
        commit: commit.into(),
        parent: parent.map(str::to_string),
        scope_digest: scope.into(),
        file: PathBuf::from(format!("/state/graphs/{graph_id}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/{graph_id}.search.db")),
        state,
        branches: vec!["main".into()],
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn registry(graphs: Vec<GraphRecord>) -> RegistryState {
    RegistryState { graphs, branches: vec![], own_layers: vec![], jobs: vec![], rebuilt_at: None, leases: vec![] }
}

#[test]
fn published_graph_answers_the_published_record_of_the_key_and_outside_inputs() {
    let key = GraphKey { repository: REPO.into(), commit: "c1".into(), parent: Some("p".into()), scope_digest: "s".into() };
    let mut unnamed = graph(1, "c1", Some("p"), "s", "o", StoreState::Published);
    unnamed.identity = None;
    let mut wrong_repository = graph(1, "c1", Some("p"), "s", "o", StoreState::Published);
    wrong_repository.repository = "/other/.git".into();
    let mut wrong_commit = graph(1, "c1", Some("p"), "s", "o", StoreState::Published);
    wrong_commit.commit = "c2".into();
    let mut wrong_identity = graph(1, "c1", Some("p"), "s", "o", StoreState::Published);
    wrong_identity.identity = Some(identity("c2", Some("p"), "s", "o"));
    #[rustfmt::skip]
    let rows: [(&str, Vec<GraphRecord>, Option<i64>); 13] = [
        ("published with the key and the outside inputs", vec![graph(1, "c1", Some("p"), "s", "o", StoreState::Published)], Some(1)),
        ("first of two matching published records", vec![graph(1, "c1", Some("p"), "s", "o", StoreState::Published), graph(2, "c1", Some("p"), "s", "o", StoreState::Published)], Some(1)),
        ("matching identity with another repository", vec![wrong_repository], None),
        ("matching identity with another commit", vec![wrong_commit], None),
        ("matching key with another identity", vec![wrong_identity], None),
        ("published with the key under other outside inputs", vec![graph(1, "c1", Some("p"), "s", "x", StoreState::Published)], None),
        ("published with the key and no identity", vec![unnamed], None),
        ("preparing with the key", vec![graph(1, "c1", Some("p"), "s", "o", StoreState::Preparing)], None),
        ("publishing with the key", vec![graph(1, "c1", Some("p"), "s", "o", StoreState::Publishing)], None),
        ("published over another parent", vec![graph(1, "c1", Some("q"), "s", "o", StoreState::Published)], None),
        ("published as a root", vec![graph(1, "c1", None, "s", "o", StoreState::Published)], None),
        ("published under another scope", vec![graph(1, "c1", Some("p"), "t", "o", StoreState::Published)], None),
        ("published under other outside inputs, and then under these",
            vec![graph(1, "c1", Some("p"), "s", "x", StoreState::Published), graph(2, "c1", Some("p"), "s", "o", StoreState::Published)], Some(2)),
    ];
    for (row, graphs, expected) in rows {
        let state = registry(graphs);
        assert_eq!(published_graph(&state, &key, "o").map(|graph| graph.graph_id), expected, "{row}");
    }
}
