use ::tool_protocol::FreshSync;
use project_fake::session::{restore_source, RecordingSync};
use ::shared_model::{Node, NodeKind};
use ::project_fake::test_graph::{source_project, symbol};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::path::Path;

use tool_node_handler::handle_node_in_session;

const INDEXED: &str = "fn target() { indexed_marker }\n";
const EDITED: &str = "fn target() { edited_marker }\n";

fn args(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { unreachable!() };
    map
}

#[test]
fn node_answer_catch_up_rows_and_stale_fallback() {
    let modes = [
        ("symbol", json!({"symbol": "target", "includeCode": true})),
        ("file", json!({"file": "src/a.rs"})),
    ];
    // (name, disk text, sync catches up, sync lent, syncs asked, source shown, listed stale)
    tool_protocol::contracts::fresh_sync::immediate(
        &RecordingSync::new(restore_source("src/a.rs", INDEXED, false)), Path::new("/repo"), Ok(1),
    );
    let rows = [
        ("stale_catch_up_caught_up", EDITED, true, true, 1, true, false),
        ("stale_catch_up_not_caught_up", EDITED, false, true, 1, false, true),
        ("stale_catch_up_no_sync", EDITED, true, false, 0, false, true),
        ("fresh_catch_up_not_needed", INDEXED, true, true, 0, true, false),
    ];
    for (mode, call) in &modes {
        for (row, (name, on_disk, catches_up, lent, syncs, shown, stale)) in rows.into_iter().enumerate() {
            let target = Node {
                end_line: 1,
                ..symbol("t", NodeKind::Function, "target", "src/a.rs", 1)
            };
            let project = source_project(
                &format!("node-answer-{mode}-{row}"),
                &[("src/a.rs", INDEXED)],
                &[target],
                &[],
            );
            project.sources.overwrite(&project.root.join("src/a.rs"), on_disk, 2).unwrap();
            let sync = RecordingSync::new(|root| {
                if catches_up {
                    project.sources.overwrite(&root.join("src/a.rs"), INDEXED, 3).unwrap();
                }
                Ok(1)
            });
            let lent_sync = Some(&sync as &dyn FreshSync).filter(|_| lent);

            let files = RefCell::default();

            let result = handle_node_in_session(&project, &args(call.clone()), None, lent_sync, &files);

            let text = &result.content[0].text;
            assert!(!result.is_error, "{mode} {name}: {text}");
            assert_eq!(sync.roots.lock().unwrap().len(), syncs, "{mode} {name}: {text}");
            assert_eq!(text.contains("indexed_marker"), shown, "{mode} {name}: {text}");
            assert!(!text.contains("edited_marker"), "{mode} {name}: {text}");
            assert_eq!(
                text.contains("\n\nStale: src/a.rs\nIndex: "),
                stale,
                "{mode} {name}: {text}"
            );
            assert_eq!(text.contains("Stale:"), stale, "{mode} {name}: {text}");
            assert_eq!(files.into_inner(), ["src/a.rs"], "{mode} {name}: files noted");
        }
    }
}
