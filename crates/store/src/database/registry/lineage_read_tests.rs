use super::{
    lineage_read as read_lineage, BranchNewest, GenerationRecord, GraphRecord, LineageGraph,
    LineageNewest, LineageStep, OwnLayerKey, OwnLayerRecord, RegistryState, StoreState,
};

fn graph(id: i64, identity: Option<&str>, branch: &str, state: StoreState) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id: id, identity: identity.map(str::to_owned), repository: "repo".into(),
        commit: format!("commit-{id}"), parent: None, scope_digest: "scope".into(),
        file: "graph.db".into(), search_index_file: "search.db".into(), state,
        branches: vec![branch.into()], last_used_at: None, unreferenced_since: None,
    }
}

fn step(branch: &str) -> LineageStep {
    LineageStep { repository: "repo".into(), branch: branch.into(), parent: None, scope_digest: "scope".into() }
}

fn pointer(branch: &str, identity: &str) -> BranchNewest {
    BranchNewest { repository: "repo".into(), branch: branch.into(), parent: None, scope_digest: "scope".into(), identity: identity.into() }
}

fn layer(previous: &str, current: &str) -> Vec<OwnLayerRecord> {
    let generation = |generation, pin: &str| GenerationRecord {
        generation, file: "own.db".into(), search_index_file: "search.db".into(),
        state: StoreState::Published, pins: vec![pin.into()],
    };
    vec![OwnLayerRecord {
        key: OwnLayerKey { folder: "repo".into(), index_folder: ".index".into() },
        current_generation: Some(2), generations: vec![generation(1, previous), generation(2, current)],
        last_used_at: None, unreferenced_since: None,
    }]
}

#[test]
fn lineage_read() {
    use StoreState::{Preparing, Published, Publishing};
    let published = LineageGraph { graph_id: 1, commit: "commit-1".into(), state: Published };
    let preparing = LineageGraph { graph_id: 2, commit: "commit-2".into(), state: Preparing };
    let publishing = LineageGraph { graph_id: 3, commit: "commit-3".into(), state: Publishing };
    let none = LineageNewest { newest: None, in_progress: None, pinned: None };
    let ready = LineageNewest { newest: Some(published.clone()), in_progress: None, pinned: None };
    let latest = LineageNewest {
        newest: Some(LineageGraph { graph_id: 3, commit: "commit-3".into(), state: Published }),
        in_progress: None, pinned: None,
    };
    let versions = |branch: &str| vec![
        graph(1, Some("old-id"), branch, Published), graph(3, Some("id"), "main", Published),
    ];
    for (case, graphs, branches, own_layers, steps, expected) in [
        ("published pointer", vec![graph(1, Some("id"), "main", Published)], vec![pointer("main", "id")],
            vec![], vec![step("main")], vec![ready.clone()]),
        ("published and preparing", vec![graph(1, Some("id"), "main", Published), graph(2, None, "main", Preparing)],
            vec![pointer("main", "id")], vec![], vec![step("main")],
            vec![LineageNewest { newest: Some(published.clone()), in_progress: Some(preparing), pinned: None }]),
        ("publishing without pointer", vec![graph(3, None, "main", Publishing)], vec![], vec![], vec![step("main")],
            vec![LineageNewest { newest: None, in_progress: Some(publishing), pinned: None }]),
        ("missing", vec![], vec![], vec![], vec![step("main")], vec![none.clone()]),
        ("different parent or scope", vec![
            GraphRecord { parent: Some("parent".into()), ..graph(4, Some("id"), "main", Preparing) },
            GraphRecord { scope_digest: "other".into(), ..graph(5, Some("id"), "main", Publishing) },
        ], vec![pointer("main", "id")], vec![], vec![step("main")], vec![none.clone()]),
        ("different repository", vec![GraphRecord { repository: "other".into(), ..graph(7, Some("id"), "main", Preparing) }],
            vec![pointer("main", "id")], vec![], vec![step("main")], vec![none.clone()]),
        ("different pointer key", vec![graph(1, Some("id"), "main", Published)], vec![
            BranchNewest { repository: "other".into(), ..pointer("main", "id") },
            BranchNewest { parent: Some("parent".into()), ..pointer("main", "id") },
            BranchNewest { scope_digest: "other".into(), ..pointer("main", "id") },
            pointer("other", "id"),
        ], vec![], vec![step("main")], vec![none.clone()]),
        ("different identity", vec![graph(1, Some("other"), "main", Published)], vec![pointer("main", "id")],
            vec![], vec![step("main")], vec![none.clone()]),
        ("reverse step order", vec![graph(1, Some("id"), "main", Published)], vec![pointer("main", "id")],
            vec![], vec![step("other"), step("main")], vec![none.clone(), ready.clone()]),
        ("publishing duplicate of the pointer's graph", vec![graph(1, Some("id"), "main", Published),
            graph(2, None, "main", Preparing), graph(6, Some("id"), "main", Publishing)], vec![pointer("main", "id")],
            vec![], vec![step("main")], vec![LineageNewest {
                newest: Some(published.clone()),
                in_progress: Some(LineageGraph { graph_id: 6, commit: "commit-6".into(), state: Publishing }),
                pinned: None,
            }]),
        ("in progress on another branch", vec![graph(1, Some("id"), "main", Published), graph(2, None, "other", Preparing)],
            vec![pointer("main", "id")], vec![], vec![step("main")], vec![ready.clone()]),
        ("pin matches", versions("main"), vec![pointer("main", "id")], layer("absent", "old-id"),
            vec![step("main")], vec![LineageNewest { pinned: Some(published), ..latest.clone() }]),
        ("no pin matches", versions("main"), vec![pointer("main", "id")], layer("absent", "absent"),
            vec![step("main")], vec![latest.clone()]),
        ("pin on another branch", versions("other"), vec![pointer("main", "id")], layer("absent", "old-id"),
            vec![step("main")], vec![latest.clone()]),
        ("pin under another parent or scope", vec![
            GraphRecord { parent: Some("parent".into()), ..graph(1, Some("old-id"), "main", Published) },
            GraphRecord { scope_digest: "other".into(), ..graph(2, Some("old-id"), "main", Published) },
            graph(3, Some("id"), "main", Published),
        ], vec![pointer("main", "id")], layer("absent", "old-id"), vec![step("main")], vec![latest.clone()]),
        ("pinned generation not current", versions("main"), vec![pointer("main", "id")], layer("old-id", "absent"),
            vec![step("main")], vec![latest]),
    ] {
        let state = RegistryState { graphs, branches, own_layers, jobs: vec![], rebuilt_at: None, leases: vec![] };
        let key = state.own_layers.first().map(|layer| &layer.key);
        assert_eq!(read_lineage(&state, key, &steps), expected, "{case}");
    }
}
