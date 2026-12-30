use ::builder::{BuildAnswer, SyncAnswer};

pub(crate) fn synced(added: &[&str], modified: &[&str], removed: &[&str]) -> SyncAnswer {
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
        not_read: vec![],
    }
}
