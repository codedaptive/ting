// codechi:test rit
//! Pins the fork's Windows metadata guard on any host: it is a pure function of the stat and the record.

use super::is_file_state_current;
use ::source_files::SourceStat;
use ::shared::FileRecord;
use ::shared::Language;

fn record(size: u64, modified_at: i64) -> FileRecord {
    FileRecord {
        path: "src/a.rs".into(),
        content_hash: "h".into(),
        language: Language::Rust,
        size,
        modified_at,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

#[test]
fn same_size_and_modification_time_is_current() {
    let stat = SourceStat { size: 10, modified_at: 1_700_000_000_123 };
    assert!(is_file_state_current(Some(stat), Some(&record(10, 1_700_000_000_123))));
}

#[test]
fn a_different_size_or_time_is_a_change() {
    let stat = SourceStat { size: 10, modified_at: 5 };
    assert!(!is_file_state_current(Some(stat), Some(&record(11, 5))));
    assert!(!is_file_state_current(Some(stat), Some(&record(10, 6))));
}

#[test]
fn a_missing_file_an_untracked_one_or_no_time_is_never_current() {
    let stat = SourceStat { size: 10, modified_at: 5 };
    assert!(!is_file_state_current(None, Some(&record(10, 5))), "gone: the removal must reach a sync");
    assert!(!is_file_state_current(Some(stat), None), "not indexed");
    let timeless = SourceStat { size: 10, modified_at: 0 };
    assert!(!is_file_state_current(Some(timeless), Some(&record(10, 0))), "the platform gave no time");
}
