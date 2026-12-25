// codechi:test zut
use std::path::PathBuf;

use super::published_graph::published_graph;
use crate::GraphKey;
use ::store::registry::{GraphRecord, RegistryState, StoreState};

fn graph(graph_id: i64, commit: &str, parent: Option<&str>, scope: &str, state: StoreState) -> GraphRecord {
    GraphRecord {
        graph_id,
        identity: Some(format!("identity-{graph_id}")),
        repository: "/repo/.git".into(),
        commit: commit.into(),
        parent: parent.map(str::to_string),
        scope_digest: scope.into(),
        file: PathBuf::from(format!("/state/graphs/identity-{graph_id}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/identity-{graph_id}.search.db")),
        state,
        branches: vec!["main".into()],
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn registry(graphs: Vec<GraphRecord>) -> RegistryState {
    RegistryState { graphs, branches: vec![], own_layers: vec![], jobs: vec![], rebuilt_at: None }
}

#[test]
fn published_graph_answers_the_published_record_of_the_key() {
    let key = GraphKey {
        repository: "/repo/.git".into(),
        commit: "c1".into(),
        parent: Some("p".into()),
        scope_digest: "s".into(),
    };
    #[rustfmt::skip]
    let rows: [(&str, Vec<GraphRecord>, Option<i64>); 7] = [
        ("published with the key", vec![graph(1, "c1", Some("p"), "s", StoreState::Published)], Some(1)),
        ("preparing with the key", vec![graph(1, "c1", Some("p"), "s", StoreState::Preparing)], None),
        ("publishing with the key", vec![graph(1, "c1", Some("p"), "s", StoreState::Publishing)], None),
        ("published over another parent", vec![graph(1, "c1", Some("q"), "s", StoreState::Published)], None),
        ("published as a root", vec![graph(1, "c1", None, "s", StoreState::Published)], None),
        ("published under another scope", vec![graph(1, "c1", Some("p"), "t", StoreState::Published)], None),
        ("published at another commit, and the key's published after it",
            vec![graph(1, "c0", Some("p"), "s", StoreState::Published), graph(2, "c1", Some("p"), "s", StoreState::Published)], Some(2)),
    ];
    for (row, graphs, expected) in rows {
        let state = registry(graphs);
        assert_eq!(published_graph(&state, &key).map(|graph| graph.graph_id), expected, "{row}");
    }
}
