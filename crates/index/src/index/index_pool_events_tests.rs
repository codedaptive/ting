// codechi:test zit
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use super::index_pool_events::IndexPoolEvents;
use super::index_test_support::empty_result;
use super::unrecorded_bundle::unrecorded_bundle;
use super::{FileBundle, FileOutcome, IndexPhase, IndexProgress, PoolEvents};
use ::store::{BatchReport, StoreError};

fn parsing(current: usize, file: &str) -> IndexProgress {
    IndexProgress { phase: IndexPhase::Parsing, current, total: 3, current_file: Some(file.to_string()) }
}

fn skipped(path: &str) -> (FileBundle, Duration) {
    (unrecorded_bundle(path, FileOutcome::Skipped, Vec::new()), Duration::from_secs(2))
}

#[test]
fn arrivals_and_late_files_report_the_files_handed_over_so_far() {
    let paths = ["a.rs".to_string(), "b.rs".to_string(), "c.rs".to_string()];
    let overrides = HashMap::new();
    let mut result = empty_result();
    let mut reports = Vec::new();
    let mut progress = |p: &IndexProgress| reports.push(p.clone());
    let mut write = |_: &[FileBundle]| -> Result<BatchReport, StoreError> { unreachable!("no batch is full") };
    let mut events = IndexPoolEvents {
        root: Path::new("/nowhere"),
        paths: &paths,
        overrides: &overrides,
        budget: &|_, _| None,
        indexed_at: 1,
        per_batch: 10,
        result: &mut result,
        buffer: Vec::new(),
        written: 0,
        failure: None,
        write: &mut write,
        progress: &mut progress,
        cancelled: &|| false,
        handed: 0,
    };
    events.arrived(2);
    assert!(events.take(0, skipped("a.rs")));
    events.late(1, Duration::from_secs(10));
    assert_eq!(events.buffer.len(), 1);
    drop(events);
    assert_eq!(reports, vec![parsing(0, "c.rs"), parsing(1, "a.rs"), parsing(1, "b.rs")]);
    assert_eq!((result.files_skipped, result.timings.extract_ms), (1, 2000.0));
}

#[test]
fn a_take_after_cancellation_stops_the_pool() {
    let paths = ["a.rs".to_string(), "b.rs".to_string(), "c.rs".to_string()];
    let overrides = HashMap::new();
    let mut result = empty_result();
    let mut progress = |_: &IndexProgress| {};
    let mut write = |_: &[FileBundle]| -> Result<BatchReport, StoreError> { unreachable!("no batch is full") };
    let mut events = IndexPoolEvents {
        root: Path::new("/nowhere"),
        paths: &paths,
        overrides: &overrides,
        budget: &|_, _| None,
        indexed_at: 1,
        per_batch: 10,
        result: &mut result,
        buffer: Vec::new(),
        written: 0,
        failure: None,
        write: &mut write,
        progress: &mut progress,
        cancelled: &|| true,
        handed: 0,
    };
    assert!(!events.take(0, skipped("a.rs")));
}
