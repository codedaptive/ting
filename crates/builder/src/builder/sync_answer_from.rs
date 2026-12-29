use super::{BuildAnswer, SyncAnswer};
use ::index::SyncResult;

impl From<&SyncResult> for SyncAnswer {
    fn from(result: &SyncResult) -> SyncAnswer {
        SyncAnswer {
            success: result.success,
            cancelled: result.cancelled,
            files_checked: result.files_checked,
            added: result.added.clone(),
            modified: result.modified.clone(),
            removed: result.removed.clone(),
            unchanged: result.unchanged,
            failed: result.failed.clone(),
            not_read: result.not_read.clone(),
            nodes_removed: result.nodes_removed,
            edges_reattached: result.edges_reattached,
            references_resurrected: result.references_resurrected,
            extraction: BuildAnswer::from(&result.extraction),
            warnings: result.warnings.clone(),
        }
    }
}
