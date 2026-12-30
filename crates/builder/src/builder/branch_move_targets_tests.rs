// codechi:test zut
use std::path::PathBuf;

use super::branch_move_targets::branch_move_targets;
use ::store::registry::{BranchNewest, BranchTip, GraphRecord, RegistryState, StoreState};

const REPO: &str = "/work/root/.git";

fn graph(id: i64, identity: &str, commit: &str) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id: id,
        identity: Some(identity.into()),
        repository: REPO.into(),
        commit: commit.into(),
        parent: None,
        scope_digest: "s1".into(),
        file: PathBuf::from(format!("/state/graphs/{identity}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/{identity}.search.db")),
        state: StoreState::Published,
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

fn tip(repository: &str, branch: &str, commit: &str) -> (String, BranchTip) {
    (repository.into(), BranchTip { branch: branch.into(), commit: commit.into() })
}

#[test]
fn branch_move_targets_names_each_newest_graph_whose_branch_points_elsewhere() {
    let graphs = vec![graph(1, "id-main", "m1"), graph(2, "id-zone", "z1"), graph(3, "id-zone-s9", "z1")];
    let main = newest("main", None, "s1", "id-main");
    let zone = newest("zone", Some("id-main"), "s1", "id-zone");
    let zone_s9 = newest("zone", Some("id-main"), "s9", "id-zone-s9");
    let lost = newest("lost", None, "s1", "id-gone");
    let rows: Vec<(&str, Vec<BranchNewest>, Vec<(String, BranchTip)>, Vec<(BranchNewest, String)>)> = vec![
        ("nothing moved", vec![main.clone(), zone.clone()], vec![tip(REPO, "main", "m1"), tip(REPO, "zone", "z1")], vec![]),
        (
            "zone moved",
            vec![main.clone(), zone.clone()],
            vec![tip(REPO, "main", "m1"), tip(REPO, "zone", "z2")],
            vec![(zone.clone(), "z2".into())],
        ),
        ("a tip of another repository", vec![zone.clone()], vec![tip("/other/.git", "zone", "z2")], vec![]),
        ("no tip read for the branch", vec![main.clone(), zone.clone()], vec![tip(REPO, "main", "m1")], vec![]),
        (
            "two newest graphs of one branch",
            vec![zone.clone(), zone_s9.clone()],
            vec![tip(REPO, "zone", "z2")],
            vec![(zone.clone(), "z2".into()), (zone_s9.clone(), "z2".into())],
        ),
        ("a newest graph the registry no longer lists", vec![lost], vec![tip(REPO, "lost", "l2")], vec![]),
    ];
    for (name, branches, tips, want) in rows {
        let state = RegistryState { graphs: graphs.clone(), branches, own_layers: Vec::new(), jobs: Vec::new(), rebuilt_at: None, leases: vec![] };
        let got: Vec<(BranchNewest, String)> =
            branch_move_targets(&state, &tips).into_iter().map(|(newest, commit)| (newest.clone(), commit)).collect();
        assert_eq!(got, want, "{name}");
    }
}
