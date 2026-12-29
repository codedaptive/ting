// codechi:test rit
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::{Node, NodeKind};
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use ::tool_support::handlers::test_graph::{source_project, symbol};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::path::Path;
use std::sync::Mutex;

use super::node_answer::node_answer;

const INDEXED: &str = "fn target() { indexed_marker }\n";
const EDITED: &str = "fn target() { edited_marker }\n";

/// Counts the syncs it is asked for; with `catches_up`, each writes the indexed text back to `src/a.rs`, so the file
/// is level with the index again.
struct RecordingSync {
    syncs: Mutex<usize>,
    catches_up: bool,
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        *self.syncs.lock().unwrap() += 1;
        if self.catches_up {
            std::fs::write(root.join("src/a.rs"), INDEXED).unwrap();
        }
        Ok(1)
    }
}

fn args(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else {
        unreachable!()
    };
    map
}

#[test]
fn node_answer_catch_up_rows_and_stale_fallback() {
    let modes = [
        ("symbol", json!({"symbol": "target", "includeCode": true})),
        ("file", json!({"file": "src/a.rs"})),
    ];
    let rows = [
        (
            "stale_catch_up_caught_up",
            EDITED,
            true,
            true,
            1,
            true,
            false,
        ),
        (
            "stale_catch_up_not_caught_up",
            EDITED,
            false,
            true,
            1,
            false,
            true,
        ),
        (
            "stale_catch_up_no_sync",
            EDITED,
            true,
            false,
            0,
            false,
            true,
        ),
        (
            "fresh_catch_up_not_needed",
            INDEXED,
            true,
            true,
            0,
            true,
            false,
        ),
    ];
    for (mode, call) in &modes {
        for (row, (name, on_disk, catches_up, lent, syncs, shown, stale)) in
            rows.into_iter().enumerate()
        {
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
            std::fs::write(project.root().join("src/a.rs"), on_disk).unwrap();
            let sync = RecordingSync {
                syncs: Mutex::new(0),
                catches_up,
            };
            let lent_sync = Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            })
            .filter(|_| lent);

            let files = RefCell::default();

            let result = node_answer(
                &project.open(),
                &args(call.clone()),
                None,
                lent_sync,
                &files,
            );

            let text = &result.content[0].text;
            assert!(!result.is_error, "{mode} {name}: {text}");
            assert_eq!(*sync.syncs.lock().unwrap(), syncs, "{mode} {name}: {text}");
            assert_eq!(
                text.contains("indexed_marker"),
                shown,
                "{mode} {name}: {text}"
            );
            assert!(!text.contains("edited_marker"), "{mode} {name}: {text}");
            assert_eq!(
                text.contains("\n\nStale: src/a.rs\nIndex: "),
                stale,
                "{mode} {name}: {text}"
            );
            assert_eq!(text.contains("Stale:"), stale, "{mode} {name}: {text}");
            assert_eq!(
                files.into_inner(),
                ["src/a.rs"],
                "{mode} {name}: files noted"
            );
        }
    }
}
