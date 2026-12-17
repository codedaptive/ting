use index_build::{engine_test_support::put, index_repo_with, IndexSeams};
use index_search::NoSearchSink;
use index_types::IndexOptions;
use index_data::{IndexPhase, IndexProgress};
use index_clock_memory::VirtualClock;
use shared::test_support::TempDir;
use shared_model::{ExtractionError, Severity};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use store_handle::Store;

const SLOW_TEXT: &str = "pub fn slow() {}\n";

/// The error a cold build records for `path` when its parse timed out.
fn timeout_entry(path: &str) -> ExtractionError {
    ExtractionError {
        message: "Parse timed out after 30000ms".to_string(),
        code: Some("parse_error".to_string()),
        file_path: Some(path.to_string()),
        line: None,
        column: None,
        severity: Severity::Error,
    }
}

#[test]
fn rit_a_file_silent_for_three_budgets_is_recorded_timed_out_and_its_late_result_dropped() {
    let dir = TempDir::new("index-repo-cold-build-timeout");
    let root = dir.join("project");
    put(&root, "src/a.rs", "pub fn a() {}\n");
    put(&root, "src/slow.rs", SLOW_TEXT);
    put(&root, "src/c.rs", "pub fn c() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let (release, held) = mpsc::channel::<()>();
    let held = Mutex::new(held);
    let (done, late_nodes) = mpsc::channel::<usize>();
    let extract = IndexSeams::default().extract;
    let seams = IndexSeams {
        extract: Arc::new(move |root, path, overrides, at, frameworks, _cancel| {
            if path != "src/slow.rs" {
                return extract(root, path, overrides, at, frameworks, &Default::default());
            }
            held.lock().unwrap().recv().unwrap();
            let bundle = extract(root, path, overrides, at, frameworks, &Default::default());
            done.send(bundle.nodes.len()).unwrap();
            bundle
        }),
        budget: Arc::new(|_, path| (path == "src/slow.rs").then_some(Duration::from_secs(10))),
        clock: Arc::new(VirtualClock::new()),
    };
    // Sorted, src/slow.rs is the third file: its handover report is the one whose `current` reaches 3. Its late
    // report names it with `current` 2, and releasing there would race the abandonment.
    let mut release = Some(release);
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Parsing && p.current == 3 && p.current_file.as_deref() == Some("src/slow.rs") {
            if let Some(release) = release.take() {
                release.send(()).unwrap();
            }
        }
    };
    let options = IndexOptions::default();
    let result = index_repo_with(&root, &store, &options, &mut NoSearchSink, &mut progress, None, seams).unwrap();
    assert!(late_nodes.recv().unwrap() > 0, "the late result had nodes");

    let row = store.file_by_path("src/slow.rs").unwrap().unwrap();
    assert_eq!(row.content_hash, ::source_model::hash_content(SLOW_TEXT));
    assert_eq!(row.node_count, 0);
    assert_eq!(row.errors, Some(vec![timeout_entry("src/slow.rs")]));
    assert!(store.nodes_by_file("src/slow.rs").unwrap().is_empty());
    assert!(!store.nodes_by_file("src/a.rs").unwrap().is_empty());
    assert!(!store.nodes_by_file("src/c.rs").unwrap().is_empty());
    assert_eq!((result.files_errored, result.files_indexed), (1, 2));
    assert!(result.errors.contains(&timeout_entry("src/slow.rs")));
}
