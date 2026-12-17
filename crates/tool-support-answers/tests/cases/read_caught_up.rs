use ::tool_protocol::FreshSync;
use project_fake::session::RecordingSync;
use ::shared_model::{FileRecord, Language};
use std::path::Path;
use tool_support_answers::{one_state_text, read_caught_up, OneStateAnswer};
use project_fake::{FakeProject, record};

const INDEXED: &str = "fn a() {}\n";

fn project(label: &str, current: &str) -> (FakeProject, FileRecord) {
    let row = record("src/a.rs", Language::Rust, INDEXED, 1);
    let rows = graph_data::StoreBatch { files: std::slice::from_ref(&row), ..Default::default() };
    let mut project = FakeProject::with_rows(Path::new("/repo").join(label), &rows).unwrap();
    project.put("src/a.rs", current);
    (project, row)
}

#[test]
fn read_caught_up_catch_up_rows_and_stale_fallback() {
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
    for (row, (name, on_disk, catches_up, syncs, expected)) in rows.into_iter().enumerate() {
        let (opened, record) = project(&format!("caught-up-{row}"), on_disk);
        let sources = &opened.sources;
        let sync = catches_up.map(|catches_up| RecordingSync::new(move |root| {
            if catches_up {
                sources.overwrite(&root.join("src/a.rs"), INDEXED, 1000).unwrap();
            }
            Ok(usize::from(catches_up))
        }));
        let mut reads = 0;
        let result = match read_caught_up(&opened, false, sync.as_ref().map(|s| s as &dyn FreshSync), |_| {
            reads += 1;
            OneStateAnswer::Answer {
                body: format!("read {reads}"),
                tail: String::new(),
                completeness: None,
                used: vec![record.clone()],
            }
        }) {
            Ok((outcome, stale)) => one_state_text(outcome, &stale),
            Err(failure) => failure,
        };
        assert_eq!(result.content[0].text, expected, "{name}");
        assert_eq!(sync.map_or(0, |s| s.roots.lock().unwrap().len()), syncs, "{name}");
    }
}
