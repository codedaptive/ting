use ::builder::{BuildAnswer, SyncAnswer};

pub(super) fn up_to_date_sync_answer() -> SyncAnswer {
    SyncAnswer {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: vec![],
        modified: vec![],
        removed: vec![],
        unchanged: 0,
        failed: vec![],
        not_read: vec![],
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        warnings: vec![],
        extraction: BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 0,
            files_indexed: 0,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 0,
            edges_created: 0,
            references_stored: 0,
            errors: vec![],
            resolution_error: None,
            total_ms: 0.0,
            warnings: vec![],
        },
    }
}
