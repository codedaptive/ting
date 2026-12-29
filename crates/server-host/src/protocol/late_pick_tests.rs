// codechi:test zit
mod integration {
    use super::super::cli_root::CliRoot;
    use super::super::late_pick::late_pick;
    use ::server_core::anchor::own_layer_key_in;
    use ::server_core::protocol::{CliCommandRequest, LayerState};
    use ::shared::test_repo::TempDir;
    use ::store::registry::{GenerationRecord, OwnLayerRecord, RegistryState, StoreState};
    use serde_json::json;
    use std::path::{Path, PathBuf};
    use std::sync::{mpsc, Arc};

    fn own_layer_at(root: &Path, state: StoreState) -> Option<Arc<RegistryState>> {
        Some(Arc::new(RegistryState {
            graphs: vec![], branches: vec![], jobs: vec![], rebuilt_at: None, leases: vec![],
            own_layers: vec![OwnLayerRecord {
                key: own_layer_key_in(root, None),
                current_generation: Some(2),
                generations: vec![GenerationRecord {
                    generation: 2, state, pins: vec![], file: PathBuf::new(), search_index_file: PathBuf::new(),
                }],
                last_used_at: None, unreferenced_since: None,
            }],
        }))
    }

    #[test]
    fn late_pick_answers_from_what_it_has() {
        use LayerState::{Queued, Running};
        let tmp = TempDir::new("late-pick");
        let start = tmp.join("src");
        std::fs::create_dir_all(&start).unwrap();
        let layered = tmp.join("layered");
        let below = layered.join("src");
        std::fs::create_dir_all(&below).unwrap();
        let unread = || (None, None, vec!["layerBuild", "indexSync"]);
        let db = ::store::location::database_path_in(&tmp.path, None);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(db, b"").unwrap();
        let mut failures = Vec::new();
        for (case, start, registry, exact, levels, bound, built, layer, expected, reads) in [
            ("lineage before queue", &start, None, true, Some(3), usize::MAX, Some(false), Queued,
                CliRoot::OverCeiling(start.clone(), 3), (Some(Queued), None, vec![])),
            ("first build running", &start, None, true, None, usize::MAX, Some(false), Running,
                CliRoot::Building(start.clone()), (Some(Running), None, vec![])),
            ("built unknown", &start, None, true, None, usize::MAX, None, Running,
                CliRoot::Ready(start.clone()), (Some(Running), None, vec![])),
            ("flat parent", &start, None, false, None, usize::MAX, None, Running,
                CliRoot::Ready(tmp.path.clone()), unread()),
            ("layered bound excludes flat parent", &start, None, false, None, 1, None, Running,
                CliRoot::Ready(start.clone()), (Some(Running), None, vec![])),
            ("exact despite flat parent", &start, None, true, None, usize::MAX, Some(true), Running,
                CliRoot::Ready(start.clone()), (Some(Running), None, vec![])),
            ("own layer published above start", &below, own_layer_at(&layered, StoreState::Published),
                false, None, usize::MAX, None, Running, CliRoot::Ready(layered.clone()), unread()),
            ("own layer still publishing", &below, own_layer_at(&layered, StoreState::Publishing),
                false, None, usize::MAX, None, Running, CliRoot::Ready(tmp.path.clone()), unread()),
            ("no registry read", &below, None,
                false, None, usize::MAX, None, Running, CliRoot::Ready(tmp.path.clone()), unread()),
        ] {
            let result = std::panic::catch_unwind(|| {
                let request: CliCommandRequest = serde_json::from_value(json!({
                    "command": "status", "args": [], "launchDir": start, "start": start, "startIsRoot": exact,
                })).unwrap();
                let (report, start_built) = mpsc::channel();
                if let Some(value) = built {
                    report.send(value).unwrap();
                }
                drop(report);
                let pick = late_pick(&request, (levels, bound, (Some(layer), None, vec![])), start_built, registry);
                match (pick.root, expected) {
                    (CliRoot::OverCeiling(root, n), CliRoot::OverCeiling(path, limit)) => {
                        assert_eq!((root, n), (path, limit), "{case}");
                    }
                    (CliRoot::Building(root), CliRoot::Building(path))
                    | (CliRoot::Ready(root), CliRoot::Ready(path)) => assert_eq!(root, path, "{case}"),
                    _ => panic!("{case}: wrong root variant"),
                }
                assert_eq!(pick.reads, reads, "{case}");
                assert_eq!(pick.built, None, "{case}");
            });
            if result.is_err() {
                failures.push(case);
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
