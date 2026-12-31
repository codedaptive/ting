// codechi:test rit
use super::sync_files_changed::sync_files_changed;
use super::synced;
use ::builder::SyncAnswer;

#[test]
fn sync_files_changed_counts_added_modified_and_removed() {
    let rows: [(&str, SyncAnswer, usize); 3] = [
        ("two added, one modified, one removed", synced(&["a.rs", "b.rs"], &["c.rs"], &["d.rs"]), 4),
        ("only removed", synced(&[], &[], &["d.rs", "e.rs", "f.rs"]), 3),
        ("all empty", synced(&[], &[], &[]), 0),
    ];
    for (case, sync, expected) in rows {
        assert_eq!(sync_files_changed(&sync), expected, "{case}");
    }
}
