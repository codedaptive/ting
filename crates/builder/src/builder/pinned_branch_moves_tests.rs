// codechi:test zut
use std::path::PathBuf;

use super::pinned_branch_moves::pinned_branch_moves;
use ::store::registry::{BranchNewest, BranchTip, GenerationRecord, GraphRecord, OwnLayerKey, OwnLayerRecord, RegistryState, StoreState};

const REPO: &str = "/work/root/.git";
const OTHER: &str = "/work/other/.git";

fn graph(id: i64, identity: &str, repository: &str, commit: &str, branches: &[&str]) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id: id,
        identity: Some(identity.into()),
        repository: repository.into(),
        commit: commit.into(),
        parent: None,
        scope_digest: "s1".into(),
        file: PathBuf::from(format!("/state/graphs/{identity}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/{identity}.search.db")),
        state: StoreState::Published,
        branches: branches.iter().map(|branch| (*branch).into()).collect(),
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn layer(folder: &str, current_pins: &[&str], old_pins: &[&str]) -> OwnLayerRecord {
    let generation = |number, pins: &[&str]| GenerationRecord {
        generation: number,
        file: PathBuf::from(format!("/state/{folder}-{number}.db")),
        search_index_file: PathBuf::from(format!("/state/{folder}-{number}.search.db")),
        state: StoreState::Published,
        pins: pins.iter().map(|pin| (*pin).into()).collect(),
    };
    OwnLayerRecord {
        key: OwnLayerKey { folder: folder.into(), index_folder: ".ting".into() },
        current_generation: Some(2),
        generations: vec![generation(1, old_pins), generation(2, current_pins)],
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn tip(repository: &str, branch: &str, commit: &str) -> (String, BranchTip) {
    (repository.into(), BranchTip { branch: branch.into(), commit: commit.into() })
}

fn newest(repository: &str, branch: &str) -> BranchNewest {
    BranchNewest {
        repository: repository.into(),
        branch: branch.into(),
        parent: None,
        scope_digest: "s1".into(),
        identity: "other-graph".into(),
    }
}

#[test]
fn pinned_branch_moves_names_moved_branches_without_newest_for_current_pins() {
    let graphs = vec![
        graph(1, "id-zone", REPO, "z1", &["zone", "release"]),
        graph(2, "id-main", REPO, "m1", &["main"]),
        graph(3, "id-other", OTHER, "o1", &["zone"]),
        graph(4, "id-old", REPO, "d1", &["old"]),
        graph(5, "id-free", REPO, "f1", &["free"]),
    ];
    let all_tips = vec![
        tip(REPO, "main", "m2"), tip(REPO, "release", "r2"), tip(REPO, "zone", "z2"),
        tip(OTHER, "zone", "o2"), tip(REPO, "old", "d2"), tip(REPO, "free", "f2"),
    ];
    let rows = vec![
        (
            "current pins, distinct graphs and branch order",
            vec![layer("one", &["id-main", "id-zone", "id-other"], &["id-old"])],
            vec![], all_tips.clone(),
            vec![("id-zone", "zone", "z2"), ("id-zone", "release", "r2"), ("id-main", "main", "m2"), ("id-other", "zone", "o2")],
        ),
        (
            "multiple layers pin the same graph only once",
            vec![layer("one", &["id-zone"], &[]), layer("two", &["id-zone"], &[])],
            vec![], all_tips.clone(), vec![("id-zone", "zone", "z2"), ("id-zone", "release", "r2")],
        ),
        (
            "newest suppresses only the matching repository and branch",
            vec![layer("one", &["id-zone", "id-other"], &[])],
            vec![newest(REPO, "zone")], all_tips.clone(),
            vec![("id-zone", "release", "r2"), ("id-other", "zone", "o2")],
        ),
        (
            "missing tip and unchanged commit are skipped",
            vec![layer("one", &["id-zone", "id-main"], &[])],
            vec![], vec![tip(REPO, "zone", "z1"), tip(REPO, "main", "m2")], vec![("id-main", "main", "m2")],
        ),
        (
            "another repository's tip does not match",
            vec![layer("one", &["id-zone"], &[])],
            vec![], vec![tip(OTHER, "zone", "z2")], vec![],
        ),
        (
            "old generation pins and unpinned graphs do not count",
            vec![layer("one", &[], &["id-old"])],
            vec![], all_tips, vec![],
        ),
    ];
    for (name, own_layers, branches, tips, want) in rows {
        let state = RegistryState { graphs: graphs.clone(), branches, own_layers, jobs: Vec::new(), rebuilt_at: None, leases: vec![] };
        let got: Vec<_> = pinned_branch_moves(&state, &tips).into_iter()
            .map(|(graph, branch, commit)| (graph.identity.as_deref().unwrap(), branch, commit))
            .collect();
        let want: Vec<_> = want.into_iter().map(|(identity, branch, commit)| (identity, branch, commit.to_owned())).collect();
        assert_eq!(got, want, "{name}");
    }
}
