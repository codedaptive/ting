// codechi:test rit
use super::explore_parts::explore_parts;
use super::explore_test_fixture::{project, SOURCE};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use std::cell::RefCell;
use std::path::Path;
use std::sync::Mutex;

/// `src/a.ts` edited on disk after indexing: same length as the indexed text, different content.
const EDITED: &str = "export function alphaFlow() { return 2; }\n";

/// Counts the syncs it is asked for; with `catches_up`, each writes the indexed text back to `src/a.ts`, so the file
/// is level with the index again.
struct RecordingSync {
    syncs: Mutex<usize>,
    catches_up: bool,
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        *self.syncs.lock().unwrap() += 1;
        if self.catches_up {
            std::fs::write(root.join("src/a.ts"), SOURCE).unwrap();
        }
        Ok(1)
    }
}

#[test]
fn explore_parts_catch_up_rows_and_stale_fallback() {
    let rows = [
        (
            "stale, catch_up brings it level: source shown",
            EDITED,
            Some(true),
            1,
            true,
            false,
        ),
        (
            "stale, catch_up leaves it: stale fallback",
            EDITED,
            Some(false),
            1,
            false,
            true,
        ),
        (
            "stale, no sync: no catch_up, stale fallback",
            EDITED,
            None,
            0,
            false,
            true,
        ),
        (
            "fresh with a sync: no catch_up",
            SOURCE,
            Some(true),
            0,
            true,
            false,
        ),
    ];
    for (name, on_disk, catches_up, syncs, shown, listed) in rows {
        let fixture = project();
        std::fs::write(fixture.root().join("src/a.ts"), on_disk).unwrap();
        let sync = catches_up.map(|catches_up| RecordingSync {
            syncs: Mutex::new(0),
            catches_up,
        });
        let files = RefCell::default();
        let (result, _) = explore_parts(
            &fixture.open(),
            "alphaFlow",
            &serde_json::Map::new(),
            None,
            true,
            sync.as_ref().map(|sync| BudgetedSync {
                sync,
                budget: FreshBudget::start(30_000),
            }),
            &files,
        );
        let text = &result.content[0].text;
        assert!(!result.is_error, "{name}: {text}");
        assert_eq!(
            sync.map_or(0, |s| *s.syncs.lock().unwrap()),
            syncs,
            "{name}"
        );
        assert_eq!(
            text.contains("alphaFlow() { return 1; }"),
            shown,
            "{name}: {text}"
        );
        assert!(!text.contains("return 2;"), "{name}: {text}");
        assert_eq!(
            text.contains("\nStale: src/a.ts\n"),
            listed,
            "{name}: {text}"
        );
        assert_eq!(text.contains("Stale:"), listed, "{name}: {text}");
        assert_eq!(files.into_inner(), ["src/a.ts"], "{name}: files noted");
    }
}
