// codechi:test rit
mod integration {
    use super::super::report_unread::report_unread;
    use cli_support::ASCII_GLYPHS;
    use index::{IndexBuildFacts, IndexState};
    use server_core::deadline::Deadline;
    use server_core::projects::{open_fake_project, OpenProjects};
    use server_core::protocol::{CliCommandCall, CliCommandRequest, LayerState};
    use std::sync::Arc;

    #[test]
    fn report_unread_marks_stacks_even_without_build_facts() {
        let request = CliCommandRequest {
            command: "status".into(), args: vec![], launch_dir: "/repo".into(), start: "/repo".into(),
            start_is_root: false, folder: None, glyphs: serde_json::Value::Null,
            env: Default::default(), stdin: None,
        };
        for (layer_state, available, last) in [
            (None, false, "worktreeMismatch"),
            (Some(LayerState::Built), false, "worktreeMismatch"),
            (Some(LayerState::Built), true, "worktreeMismatch"),
        ] {
            let call = CliCommandCall {
                status_registry: None,
                request: &request, index_root: "/repo".into(),
                projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
                layer_state, queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None,
                savings: None, deadline: Deadline::unbounded(), not_read_in_time: vec![],
            };
            let facts = available.then_some(IndexBuildFacts {
                state: Some(IndexState::Partial), built_with_version: None,
                built_with_extraction_version: None, stale: false,
            });
            let mut out = Vec::new();
            report_unread(&call, Some(facts), Some(15), None, true, &ASCII_GLYPHS, &mut out).unwrap();
            let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
            assert_eq!(value.get("lineage"), Some(&serde_json::Value::Null));
            assert_eq!(value["index"]["storeFormat"], 15);
            let late = value["notReadInTime"].as_array().unwrap();
            assert_eq!(late.last().unwrap(), last);
            assert!(!late.iter().any(|part| part == "index" || part == "indexState"));
            assert!(value["index"].is_object());
            if !available {
                assert_eq!(value["index"].get("state"), Some(&serde_json::Value::Null));
            }
            assert!(value.get("completeness").is_none());
        }
    }
}
