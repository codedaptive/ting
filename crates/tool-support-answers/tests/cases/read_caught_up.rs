use ::tool_protocol::{FreshSync, FreshSyncError};
use ::shared::{FileRecord, Language};
use source_model::hash_content;
use std::path::Path;
use std::sync::Mutex;
use tool_support_answers::{one_state_text, read_caught_up, OneStateAnswer};
use graph_reader::contracts::rows::file;
use project_fake::FakeProject;

const INDEXED: &str = "fn a() {}\n";

/// A completed sync advances the row returned to the next read.
struct RecordingSync<'a> {
    syncs: Mutex<usize>,
    update: Option<(&'a Mutex<FileRecord>, &'a str)>,
}

impl FreshSync for RecordingSync<'_> {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        *self.syncs.lock().unwrap() += 1;
        if let Some((record, text)) = self.update {
            record.lock().unwrap().content_hash = hash_content(text);
        }
        Ok(1)
    }
}

#[test]
fn read_caught_up_catch_up_rows_and_stale_fallback() {
    tool_protocol::contracts::fresh_sync::immediate(
        &RecordingSync { syncs: Mutex::new(0), update: None }, Path::new("/repo"), Ok(1),
    );
    let rows = [
        // (name, disk text, lent sync that catches up?, syncs asked, answer)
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
        ("fresh with a sync: no catch-up", INDEXED, Some(true), 0, "read 1\n\nIndex: no revision write 1"),
        (
            "stale, catch-up not caught up: second read still stale",
            "fn a() { edited }\n",
            Some(false),
            1,
            "read 2\n\nStale: src/a.rs\nIndex: no revision write 1",
        ),
    ];
    for (name, on_disk, catches_up, syncs, expected) in rows {
        let indexed = FileRecord { content_hash: hash_content(INDEXED), ..file("src/a.rs", Language::Rust) };
        let rows = graph_api::StoreBatch { files: std::slice::from_ref(&indexed), ..Default::default() };
        let mut opened = FakeProject::with_rows("/fixture", &rows).unwrap();
        opened.sources.insert(opened.root.join("src/a.rs"), on_disk, 1);
        let record = Mutex::new(indexed);
        let sync = catches_up.map(|advance| RecordingSync {
            syncs: Mutex::new(0), update: advance.then_some((&record, on_disk)),
        });
        let mut reads = 0;
        let result = match read_caught_up(&opened, false, sync.as_ref().map(|s| s as &dyn FreshSync), |_| {
            reads += 1;
            OneStateAnswer::Answer {
                body: format!("read {reads}"),
                tail: String::new(),
                completeness: None,
                used: vec![record.lock().unwrap().clone()],
            }
        }) {
            Ok((outcome, stale)) => one_state_text(outcome, &stale),
            Err(failure) => failure,
        };
        assert_eq!(result.content[0].text, expected, "{name}");
        assert_eq!(sync.map_or(0, |s| *s.syncs.lock().unwrap()), syncs, "{name}");
    }
}
