// codechi:test rit
use super::{one_state_text, read_caught_up, OneStateAnswer};
use crate::checkpoint::{BudgetedSync, FreshBudget};
use crate::project::test_project::{file_record, TestProject};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::{FileRecord, Language};
use ::source_files::hash_content;
use std::path::Path;
use std::sync::Mutex;

const INDEXED: &str = "fn a() {}\n";

pub(crate) struct RecordingSync {
    pub(crate) syncs: Mutex<usize>,
    pub(crate) catches_up: bool,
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

/// A project indexing `src/a.rs` as `INDEXED`, with `on_disk` written there.
fn project(label: &str, on_disk: &str) -> (TestProject, FileRecord) {
    let record = FileRecord {
        content_hash: hash_content(INDEXED),
        ..file_record("src/a.rs", Language::Rust, 1)
    };
    let test_project =
        TestProject::with_rows(label, &[], &[], std::slice::from_ref(&record), false);
    std::fs::create_dir_all(test_project.root().join("src")).unwrap();
    std::fs::write(test_project.root().join("src/a.rs"), on_disk).unwrap();
    (test_project, record)
}

#[test]
fn read_caught_up_catch_up_rows_and_stale_fallback() {
    let rows = [
        (
            "stale with a sync: caught up, second read answered",
            "fn a() { edited }\n",
            Some(true),
            1,
            "read 2\n\nIndex: no revision write 1",
        ),
        (
            "stale with no sync: first read answered stale",
            "fn a() { edited }\n",
            None,
            0,
            "read 1\n\nStale: src/a.rs\nIndex: no revision write 1",
        ),
        (
            "fresh with a sync: no catch-up",
            INDEXED,
            Some(true),
            0,
            "read 1\n\nIndex: no revision write 1",
        ),
        (
            "stale, catch-up not caught up: second read still stale",
            "fn a() { edited }\n",
            Some(false),
            1,
            "read 2\n\nStale: src/a.rs\nIndex: no revision write 1",
        ),
    ];
    for (row, (name, on_disk, catches_up, syncs, expected)) in rows.into_iter().enumerate() {
        let (test_project, record) = project(&format!("caught-up-{row}"), on_disk);
        let opened = test_project.open();
        let sync = catches_up.map(|catches_up| RecordingSync {
            syncs: Mutex::new(0),
            catches_up,
        });
        let mut reads = 0;
        let result = match read_caught_up(
            &opened,
            false,
            sync.as_ref().map(|sync| BudgetedSync {
                sync,
                budget: FreshBudget::start(30_000),
            }),
            |_| {
                reads += 1;
                OneStateAnswer::Answer {
                    body: format!("read {reads}"),
                    tail: String::new(),
                    completeness: None,
                    used: vec![record.clone()],
                }
            },
        ) {
            Ok((outcome, stale, _)) => one_state_text(outcome, &stale),
            Err(failure) => failure,
        };
        assert_eq!(result.content[0].text, expected, "{name}");
        assert_eq!(
            sync.map_or(0, |s| *s.syncs.lock().unwrap()),
            syncs,
            "{name}"
        );
    }
}
