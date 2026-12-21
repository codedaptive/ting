use std::sync::atomic::AtomicBool;

use ::shared::stop_requested;
use crate::{new_index_result, IndexResult, SyncResult};

pub(crate) fn stopped_result(cancel: Option<&AtomicBool>) -> Option<SyncResult> {
    stop_requested(cancel).then(|| SyncResult {
        success: false,
        cancelled: true,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: IndexResult {
            cancelled: true,
            ..new_index_result(0, 0.0)
        },
        warnings: Vec::new(),
    })
}
