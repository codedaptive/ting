// codechi:test zit
mod integration {
    use super::super::cli_root::CliRoot;
    use super::super::late_pick::late_pick;
    use ::server_core::protocol::{CliCommandRequest, LayerState};
    use ::shared::test_repo::TempDir;
    use serde_json::json;
    use std::sync::mpsc;

    #[test]
    fn late_pick_answers_from_what_it_has() {
        use LayerState::{Queued, Running};
        let tmp = TempDir::new("late-pick");
        let start = tmp.join("src");
        std::fs::create_dir_all(&start).unwrap();
        let db = ::store::location::database_path_in(&tmp.path, None);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(db, b"").unwrap();
        let mut failures = Vec::new();
        for (case, exact, levels, built, layer, expected, reads) in [
            ("lineage before queue", true, Some(3), Some(false), Queued,
                CliRoot::OverCeiling(start.clone(), 3), (Some(Queued), None, vec![])),
            ("first build running", true, None, Some(false), Running,
                CliRoot::Building(start.clone()), (Some(Running), None, vec![])),
            ("built unknown", true, None, None, Running,
                CliRoot::Ready(start.clone()), (Some(Running), None, vec![])),
            ("flat parent", false, None, None, Running,
                CliRoot::Ready(tmp.path.clone()), (None, None, vec!["layerBuild", "indexSync"])),
            ("exact despite flat parent", true, None, Some(true), Running,
                CliRoot::Ready(start.clone()), (Some(Running), None, vec![])),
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
                let pick = late_pick(&request, (levels, (Some(layer), None, vec![])), start_built);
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
