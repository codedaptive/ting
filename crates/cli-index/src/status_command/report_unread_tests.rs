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
        for (layer_state, available, late_facts, json) in [
            (None, false, false, true),
            (Some(LayerState::Built), false, false, true),
            (Some(LayerState::Built), true, false, true),
            (None, false, true, true),
            (None, false, true, false),
            (None, false, false, false),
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
            let parts = report_unread(&call, if late_facts { None } else { Some(facts) }, Some(15), None, json, &ASCII_GLYPHS, &mut out).unwrap();
            assert_eq!(parts.contains(&StatusPart::Index), late_facts);
            if json {
                let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
                assert_eq!(value.get("lineage"), Some(&serde_json::Value::Null));
                assert_eq!(value["index"]["storeFormat"], 15);
                let late = value["notReadInTime"].as_array().unwrap();
                if !late_facts {
                    assert_eq!(late.last().unwrap(), "worktreeMismatch", "{value}");
                }
                for key in ["index", "builtWithVersion", "builtWithExtractionVersion", "state"] {
                    assert!(!late.iter().any(|part| part == key), "{key}: {value}");
                }
                assert_eq!(late.iter().any(|part| part == "indexState"), late_facts, "{value}");
                if late_facts {
                    assert!(value.get("indexState").is_none(), "{value}");
                }
                assert!(value["index"].is_object());
                if !available {
                    for key in ["builtWithVersion", "builtWithExtractionVersion", "state"] {
                        assert_eq!(value["index"].get(key), Some(&serde_json::Value::Null), "{key}: {value}");
                    }
                }
                assert!(value.get("completeness").is_none());
            } else {
                let text = String::from_utf8(out).unwrap();
                assert!(text.contains("Index:   unknown, built with unknown (extraction unknown)"), "{text}");
                let line = text.lines().find(|line| line.starts_with("Not read in time:")).unwrap();
                assert!(!line.contains("index format and state"), "{text}");
                if late_facts {
                    assert!(line.ends_with(", index state"), "{text}");
                } else {
                    assert!(!line.contains("index state"), "{text}");
                }
            }
        }
    }
}
