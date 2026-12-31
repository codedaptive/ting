// codechi:test zut
use std::path::PathBuf;

use super::recorded_lineage_folders::recorded_lineage_folders;
use ::store::registry::{BranchNewest, GraphRecord, OwnLayerKey, OwnLayerRecord, RegistryState, StoreState};

fn own_layer(folder: &str, index_folder: &str) -> OwnLayerRecord {
    OwnLayerRecord {
        key: OwnLayerKey { folder: folder.into(), index_folder: index_folder.into() },
        current_generation: Some(1),
        generations: Vec::new(),
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn graph() -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id: 1,
        identity: Some("id-main".into()),
        repository: "/work/graphed/.git".into(),
        commit: "m1".into(),
        parent: None,
        scope_digest: "s1".into(),
        file: PathBuf::from("/state/graphs/id-main.db"),
        search_index_file: PathBuf::from("/state/graphs/id-main.search.db"),
        state: StoreState::Published,
        branches: vec!["main".into()],
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn newest() -> BranchNewest {
    BranchNewest {
        repository: "/work/graphed/.git".into(),
        branch: "main".into(),
        parent: None,
        scope_digest: "s1".into(),
        identity: "id-main".into(),
    }
}

#[test]
fn recorded_lineage_folders_names_own_layer_folders_and_layered_projects_once() {
    let rows: Vec<(&str, Vec<OwnLayerRecord>, Vec<&str>, Vec<&str>)> = vec![
        (
            "own layers only",
            vec![own_layer("/work/b", ".ccting"), own_layer("/work/a", ".ccting"), own_layer("/work/a", ".other")],
            vec![],
            vec!["/work/a", "/work/b"],
        ),
        ("layered projects only", vec![], vec!["/work/d", "/work/c"], vec!["/work/c", "/work/d"]),
        (
            "both, overlapping",
            vec![own_layer("/work/a", ".ccting"), own_layer("/work/b", ".ccting")],
            vec!["/work/b", "/work/c"],
            vec!["/work/a", "/work/b", "/work/c"],
        ),
        ("graphs and branches only", vec![], vec![], vec![]),
    ];
    for (name, own_layers, projects, want) in rows {
        let state = RegistryState {
            graphs: vec![graph()],
            branches: vec![newest()],
            own_layers,
            jobs: Vec::new(),
            rebuilt_at: None,
            leases: vec![],
        };
        let projects: Vec<String> = projects.into_iter().map(str::to_owned).collect();
        let got: Vec<String> = recorded_lineage_folders(&state, &projects).into_iter().collect();
        assert_eq!(got, want, "{name}");
    }
}
