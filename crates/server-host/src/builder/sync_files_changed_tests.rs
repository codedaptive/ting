// codechi:test rit
use super::sync_files_changed::sync_files_changed;
use ::builder::{BuildAnswer, SyncAnswer};

/// A sync with the given path lists; its other counts are nonzero so a sum that read them would show.
fn synced(added: &[&str], modified: &[&str], removed: &[&str]) -> SyncAnswer {
    let paths = |list: &[&str]| list.iter().map(|p| p.to_string()).collect();
    SyncAnswer {
        success: true,
        cancelled: false,
        files_checked: 9,
        added: paths(added),
        modified: paths(modified),
        removed: paths(removed),
        unchanged: 5,
        failed: vec!["src/e.rs".into()],
        nodes_removed: 3,
        edges_reattached: 2,
        references_resurrected: 1,
        extraction: BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 3,
            files_indexed: 3,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 7,
            edges_created: 6,
            references_stored: 4,
            errors: vec![],
            resolution_error: None,
            total_ms: 12.5,
            warnings: vec![],
        },
        warnings: vec![],
    }
}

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
