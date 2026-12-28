use super::render_stale_layer::render_stale_layer;
use cli_support::{Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
use super::status_facts::StatusFacts;
use server_core::projects::StatusLineageRead;
use store::{IndexCompletion, LayerId, LayerState};
use tool_support::handlers::stale_layer_answer;

#[test]
fn stale_layer_keeps_project_and_index_metadata_with_guidance() {
    let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
    let facts = ::index::IndexBuildFacts {
        state: Some(::index::IndexState::Complete),
        built_with_version: Some("1.1.3".into()),
        built_with_extraction_version: Some(12),
        stale: false,
    };
    let status = StatusFacts {
        project_path: "/repo".into(),
        index_path: "/repo/.data".into(),
        lineage: Some(StatusLineageRead::NotRead),
        ..Default::default()
    };
    let layer = LayerId::new("/repo/.data/index.db");
    let tail = concat!(
        "The index layer for /repo is being brought up to date over its base's new revision, ",
        "so it has no answer yet: call again shortly."
    );
    let detail = "the index's last build or sync did not finish in /base, and a sync is finishing it";
    for (read, json, unfinished) in [
        (true, false, false), (true, true, false), (false, false, false), (false, true, false),
        (true, false, true), (true, true, true),
    ] {
        let mut states = vec![LayerState {
            layer: layer.clone(),
            recorded_revision: None,
            writes: 1,
            completion: IndexCompletion::Complete,
            origin: None,
        }];
        if unfinished {
            states.push(LayerState {
                layer: LayerId::new("/base/.data/index.db"), recorded_revision: None, writes: 1,
                completion: IndexCompletion::Incomplete, origin: None,
            });
        }
        let mut out = Vec::new();
        render_stale_layer(
            &status, read.then_some(&facts), None,
            stale_layer_answer(&layer, states, false), json, &glyphs, &mut out,
        ).unwrap();
        if json {
            let report: serde_json::Value = serde_json::from_slice(&out).unwrap();
            assert_eq!(report["message"], tail);
            assert_eq!(report["projectPath"], "/repo");
            assert_eq!(report["index"].get("storeFormat"), Some(&serde_json::Value::Null));
            assert_eq!(report["index"].get("currentStoreFormat"), Some(&serde_json::json!(15)));
            if unfinished {
                assert_eq!(report["index"].get("state"), Some(&serde_json::Value::Null));
                assert_eq!(report["completeness"]["reasons"][0]["kind"], "incomplete-index");
                assert_eq!(report["completeness"]["reasons"][0]["detail"], detail);
            } else if read {
                assert_eq!(report["index"]["state"], "complete");
                assert_eq!(report.get("notReadInTime"), None);
            } else {
                assert_eq!(report["index"], serde_json::json!({
                    "builtWithVersion": null, "builtWithExtractionVersion": null,
                    "currentExtractionVersion": ::extract_base::EXTRACTION_VERSION, "state": null,
                    "storeFormat": null, "currentStoreFormat": 15
                }));
                assert_eq!(report.get("notReadInTime"), None);
            }
        } else {
            let text = String::from_utf8(out).unwrap();
            let index = "Index:   complete, built with 1.1.3 (extraction 12)";
            let unread = "Not read in time: index format and state";
            let (shown, absent) = if unfinished {
                assert!(text.lines().any(|line| line == format!("May be missing edges: {detail}")), "{text}");
                assert!(!text.lines().any(|line| line.starts_with("Index:   complete")), "{text}");
                ("Index:   unknown, built with 1.1.3 (extraction 12)", unread)
            } else if read {
                (index, unread)
            } else {
                ("Index:   unknown, built with unknown (extraction unknown)", unread)
            };
            for expected in ["Project: /repo", shown, tail] {
                assert!(text.lines().any(|line| line == expected), "{text}");
            }
            assert!(text.contains(&format!("{shown}\nFormat:  unknown\n")), "{text}");
            assert!(!text.lines().any(|line| line == absent), "{text}");
        }
    }
}
