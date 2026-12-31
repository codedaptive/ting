// codechi:test zit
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
        for (layer_state, available, late_facts, store_format, open_busy, json) in [
            (None, false, false, Some(15), false, true),
            (Some(LayerState::Built), false, false, Some(15), false, true),
            (Some(LayerState::Built), true, false, Some(15), false, true),
            (None, false, true, Some(15), false, true),
            (None, false, true, Some(15), false, false),
            (None, false, true, Some(15), true, true),
            (None, false, true, Some(15), true, false),
            (None, false, false, None, true, true),
            (None, false, false, None, true, false),
            (None, false, false, None, false, true),
            (None, false, false, None, false, false),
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
            let parts = report_unread(&call, if late_facts { None } else { Some(facts) }, store_format, open_busy, None, json, &ASCII_GLYPHS, &mut out).unwrap();
            assert_eq!(parts.contains(&StatusPart::Index), late_facts);
            assert_eq!(parts.contains(&StatusPart::IndexState), !open_busy);
            if json {
                let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
                assert_eq!(value.get("lineage"), Some(&serde_json::Value::Null));
                assert_eq!(value["index"]["storeFormat"], serde_json::json!(store_format));
                let late = value["notReadInTime"].as_array().unwrap();
                for key in ["index", "builtWithVersion", "builtWithExtractionVersion", "state"] {
                    assert!(!late.iter().any(|part| part == key), "{key}: {value}");
                }
                assert_eq!(late.iter().any(|part| part == "indexState"), !open_busy, "{value}");
                assert!(value.get("indexState").is_none(), "{value}");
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
                if open_busy {
                    assert!(!line.contains("index state"), "{text}");
                } else {
                    assert!(line.ends_with(", index state"), "{text}");
                }
            }
        }
    }
}
