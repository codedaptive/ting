// codechi:test zut
use std::path::PathBuf;

use super::newest_graph_source::newest_graph_source;
use crate::GraphTarget;
use ::store::registry::{BranchNewest, GraphRecord, RegistryState, StoreState};

const REPO: &str = "/repo/.git";

fn graph(graph_id: i64, parent: &str, state: StoreState) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id,
        identity: Some(format!("identity-{graph_id}")),
        repository: REPO.into(),
        commit: format!("c{graph_id}"),
        parent: Some(parent.into()),
        scope_digest: "s".into(),
        file: PathBuf::from(format!("/state/graphs/identity-{graph_id}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/identity-{graph_id}.search.db")),
        state,
        branches: vec!["zone".into()],
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn newest(repository: &str, branch: &str, parent: &str, scope: &str, graph_id: i64) -> BranchNewest {
    BranchNewest {
        repository: repository.into(),
        branch: branch.into(),
        parent: Some(parent.into()),
        scope_digest: scope.into(),
        identity: format!("identity-{graph_id}"),
    }
}

#[test]
fn newest_graph_source_answers_the_branch_newest_published_graph_same_parent_first() {
    let target = GraphTarget {
        repository: REPO.into(),
        dir: "/repo".into(),
        branch: "zone".into(),
        commit: "c9".into(),
        parent: Some("p".into()),
        scope_digest: "s".into(),
    };
    let graphs = vec![graph(1, "p", StoreState::Published), graph(2, "q", StoreState::Published), graph(3, "p", StoreState::Retiring)];
    #[rustfmt::skip]
    let rows: [(&str, Vec<BranchNewest>, Option<i64>); 8] = [
        ("no newest for the branch", vec![], None),
        ("the newest over the same parent", vec![newest(REPO, "zone", "p", "s", 1)], Some(1)),
        ("only a newest over another parent", vec![newest(REPO, "zone", "q", "s", 2)], Some(2)),
        ("the same parent before another parent listed first",
            vec![newest(REPO, "zone", "q", "s", 2), newest(REPO, "zone", "p", "s", 1)], Some(1)),
        ("the newest of another branch", vec![newest(REPO, "main", "p", "s", 1)], None),
        ("the newest under another scope", vec![newest(REPO, "zone", "p", "t", 1)], None),
        ("the newest of another repository", vec![newest("/other/.git", "zone", "p", "s", 1)], None),
        ("the newest names a graph that is not published", vec![newest(REPO, "zone", "p", "s", 3)], None),
    ];
    for (row, branches, expected) in rows {
        let state = RegistryState { graphs: graphs.clone(), branches, own_layers: vec![], jobs: vec![], rebuilt_at: None, leases: vec![] };
        assert_eq!(newest_graph_source(&state, &target).map(|graph| graph.graph_id), expected, "{row}");
    }
}
