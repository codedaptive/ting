// codechi:test zut
use super::open_catch_up_owed::open_catch_up_owed;
use ::index::{new_index_result, SyncResult};
use ::store::IndexCompletion;

fn synced(success: bool, cancelled: bool) -> SyncResult {
    SyncResult {
        success,
        cancelled,
        files_checked: 3,
        added: vec!["src/a.rs".to_string()],
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 2,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(1, 0.5),
        warnings: Vec::new(),
    }
}

#[test]
fn open_catch_up_owed_unless_the_open_synced_over_the_current_base() {
    let done = synced(true, false);
    let cancelled = synced(false, true);
    let failed = synced(false, false);
    let rows: [(&str, Option<&SyncResult>, Option<IndexCompletion>, bool); 7] = [
        (
            "synced, pin current, stack complete: none owed",
            Some(&done),
            Some(IndexCompletion::Complete),
            false,
        ),
        (
            "synced, then the base moved (stale pin): owed",
            Some(&done),
            None,
            true,
        ),
        (
            "synced, stack incomplete: owed",
            Some(&done),
            Some(IndexCompletion::Incomplete),
            true,
        ),
        (
            "synced, stack unrecorded: owed",
            Some(&done),
            Some(IndexCompletion::Unrecorded),
            true,
        ),
        (
            "layer reused without a sync: owed",
            None,
            Some(IndexCompletion::Complete),
            true,
        ),
        (
            "sync cancelled: owed",
            Some(&cancelled),
            Some(IndexCompletion::Complete),
            true,
        ),
        (
            "sync failed: owed",
            Some(&failed),
            Some(IndexCompletion::Complete),
            true,
        ),
    ];
    for (name, result, stack, owed) in rows {
        assert_eq!(open_catch_up_owed(result, stack), owed, "{name}");
    }
}
