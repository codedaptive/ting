// codechi:test rit
mod integration {
    use super::super::report_unread::report_unread;
    use super::super::status_part::StatusPart;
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
        for (layer_state, available, first, last) in [
            (None, false, StatusPart::Index, "worktreeMismatch"),
            (Some(LayerState::Built), false, StatusPart::Index, "indexState"),
            (Some(LayerState::Built), true, StatusPart::Counts, "indexState"),
        ] {
            let call = CliCommandCall {
                request: &request, index_root: "/repo".into(),
                projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
                layer_state, queue_place: None, rebuild_in_progress: false, fresh_sync: None,
                savings: None, deadline: Deadline::unbounded(), not_read_in_time: vec![],
            };
            let facts = available.then_some(IndexBuildFacts {
                state: Some(IndexState::Partial), built_with_version: None,
                built_with_extraction_version: None, stale: false,
            });
            let mut out = Vec::new();
            assert_eq!(report_unread(&call, facts, true, &ASCII_GLYPHS, &mut out).unwrap(), [first]);
            let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
            assert_eq!(value["notReadInTime"].as_array().unwrap().last().unwrap(), last);
            assert!(value.get("completeness").is_none());
        }
    }
}
