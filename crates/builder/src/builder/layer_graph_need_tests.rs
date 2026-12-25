// codechi:test zut
use std::path::PathBuf;

use super::graph_need::GraphNeed;
use super::layer_graph_need::layer_graph_need;
use crate::GraphTarget;
use ::store::registry::{BranchNewest, GraphRecord, RegistryState, StoreState};

const REPO: &str = "/work/root/.git";

fn graph(id: i64, identity: Option<&str>, commit: &str, parent: Option<&str>, scope: &str, state: StoreState) -> GraphRecord {
    GraphRecord {
        graph_id: id,
        identity: identity.map(str::to_owned),
        repository: REPO.into(),
        commit: commit.into(),
        parent: parent.map(str::to_owned),
        scope_digest: scope.into(),
        file: PathBuf::from(format!("/state/graphs/{id}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/{id}.search.db")),
        state,
        branches: Vec::new(),
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn newest(branch: &str, parent: Option<&str>, scope: &str, identity: &str) -> BranchNewest {
    BranchNewest {
        repository: REPO.into(),
        branch: branch.into(),
        parent: parent.map(str::to_owned),
        scope_digest: scope.into(),
        identity: identity.into(),
    }
}

fn target(branch: &str, commit: &str, parent: Option<&str>, scope: &str) -> GraphTarget {
    GraphTarget {
        repository: REPO.into(),
        dir: REPO.into(),
        branch: branch.into(),
        commit: commit.into(),
        parent: parent.map(str::to_owned),
        scope_digest: scope.into(),
    }
}

#[test]
fn layer_graph_need_prepares_the_first_step_with_no_published_graph_root_first() {
    let root = || graph(1, Some("id-root"), "c1", None, "s1", StoreState::Published);
    let zone = || graph(2, Some("id-zone"), "c2", Some("id-root"), "s2", StoreState::Published);
    let rows: Vec<(&str, Vec<GraphRecord>, Vec<BranchNewest>, GraphNeed)> = vec![
        ("nothing published", vec![], vec![], GraphNeed::Prepare(target("main", "c1", None, "s1"), true)),
        ("root published", vec![root()], vec![], GraphNeed::Prepare(target("zone", "c2", Some("id-root"), "s2"), false)),
        ("both published", vec![root(), zone()], vec![], GraphNeed::Ready),
        (
            "root still preparing",
            vec![graph(1, None, "c1", None, "s1", StoreState::Preparing)],
            vec![],
            GraphNeed::Prepare(target("main", "c1", None, "s1"), true),
        ),
        (
            "root published under another scope",
            vec![graph(1, Some("id-old-scope"), "c1", None, "s0", StoreState::Published)],
            vec![newest("main", None, "s0", "id-old-scope")],
            GraphNeed::Prepare(target("main", "c1", None, "s1"), true),
        ),
        (
            "root branch has an older published graph to copy",
            vec![graph(1, Some("id-older"), "c0", None, "s1", StoreState::Published)],
            vec![newest("main", None, "s1", "id-older")],
            GraphNeed::Prepare(target("main", "c1", None, "s1"), false),
        ),
        (
            "zone graph published over another parent",
            vec![root(), graph(2, Some("id-zone-other"), "c2", Some("id-other"), "s2", StoreState::Published)],
            vec![],
            GraphNeed::Prepare(target("zone", "c2", Some("id-root"), "s2"), false),
        ),
    ];
    let steps = [("main".to_owned(), "c1".to_owned(), "s1".to_owned()), ("zone".to_owned(), "c2".to_owned(), "s2".to_owned())];
    for (name, graphs, branches, want) in rows {
        let state = RegistryState { graphs, branches, own_layers: Vec::new(), jobs: Vec::new(), rebuilt_at: None };
        assert_eq!(layer_graph_need(&state, REPO, REPO, &steps), want, "{name}");
    }
}
