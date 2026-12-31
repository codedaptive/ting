// codechi:test rit
mod integration {
    use super::super::report_stale_layer::report_stale_layer;
    use super::super::status_part::StatusPart;
    use cli_support::ASCII_GLYPHS;
    use index::{IndexBuildFacts, IndexState};
    use server_core::deadline::Deadline;
    use server_core::projects::{open_fake_project, OpenProjects};
    use server_core::protocol::{CliCommandCall, CliCommandRequest};
    use std::sync::Arc;
    use store::{IndexCompletion, LayerId, LayerState};
    use tool_support::handlers::stale_layer_answer;

    #[test]
    fn report_stale_layer_keeps_late_index_out_of_output() {
        let request = CliCommandRequest {
            command: "status".into(), args: vec![], launch_dir: "/repo".into(), start: "/repo".into(),
            start_is_root: false, folder: None, glyphs: serde_json::Value::Null,
            env: Default::default(), stdin: None,
        };
        for (late, json) in [(true, true), (true, false), (false, true), (false, false)] {
            let call = CliCommandCall {
                status_registry: None, request: &request, index_root: "/repo".into(),
                projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
                layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false,
                fresh_sync: None, savings: None, deadline: Deadline::unbounded(), not_read_in_time: vec![],
            };
            let layer = LayerId::new("/repo/.data/index.db");
            let states = vec![LayerState {
                layer: layer.clone(), recorded_revision: None, writes: 1,
                completion: IndexCompletion::Complete, origin: None,
            }];
            let facts = IndexBuildFacts {
                state: Some(IndexState::Complete), built_with_version: Some("1.1.3".into()),
                built_with_extraction_version: Some(12), stale: false,
            };
            let mut out = Vec::new();
            let parts = report_stale_layer(
                &call, if late { None } else { Some(Some(facts)) }, None, None,
                stale_layer_answer(&layer, states, false), json, &ASCII_GLYPHS, &mut out,
            ).unwrap();
            assert_eq!(parts.contains(&StatusPart::Index), late);
            if json {
                let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
                assert!(value["index"].is_object(), "{value}");
                if late {
                    for key in ["builtWithVersion", "builtWithExtractionVersion", "state"] {
                        assert_eq!(value["index"].get(key), Some(&serde_json::Value::Null), "{key}: {value}");
                    }
                }
                if let Some(unread) = value.get("notReadInTime").and_then(|v| v.as_array()) {
                    for key in ["index", "indexState", "builtWithVersion", "builtWithExtractionVersion", "state"] {
                        assert!(!unread.iter().any(|part| part == key), "{key}: {value}");
                    }
                }
            } else {
                let text = String::from_utf8(out).unwrap();
                if late {
                    assert!(text.contains("Index:   unknown, built with unknown (extraction unknown)"), "{text}");
                }
                assert!(!text.contains("index format and state"), "{text}");
            }
        }
    }
}
