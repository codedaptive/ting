use super::is_publishing_duplicate::is_publishing_duplicate;
use super::{GraphRecord, RegistryState, StoreState};

fn graph(id: i64, identity: Option<&str>, state: StoreState) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id: id,
        identity: identity.map(str::to_owned),
        repository: "repo".into(),
        commit: "commit".into(),
        parent: None,
        scope_digest: "scope".into(),
        file: "graph.db".into(),
        search_index_file: "search.db".into(),
        state,
        branches: vec![],
        last_used_at: None,
        unreferenced_since: None,
    }
}

#[test]
fn publishing_duplicate() {
    use StoreState::{Preparing, Published, Publishing};

    for (case, graphs, target, expected) in [
        (
            "published twin",
            vec![graph(1, Some("a"), Publishing), graph(2, Some("a"), Published)],
            0,
            true,
        ),
        (
            "different identity",
            vec![graph(1, Some("a"), Publishing), graph(2, Some("b"), Published)],
            0,
            false,
        ),
        (
            "no published row",
            vec![graph(1, Some("a"), Publishing), graph(2, Some("a"), Preparing)],
            0,
            false,
        ),
        (
            "published target",
            vec![graph(1, Some("a"), Published), graph(2, Some("a"), Publishing)],
            0,
            false,
        ),
        (
            "missing identities",
            vec![graph(1, None, Publishing), graph(2, None, Published)],
            0,
            false,
        ),
    ] {
        let state = RegistryState {
            graphs,
            branches: vec![],
            own_layers: vec![],
            jobs: vec![],
            rebuilt_at: None,
            leases: vec![],
        };
        assert_eq!(is_publishing_duplicate(&state, &state.graphs[target]), expected, "{case}");
    }
}
