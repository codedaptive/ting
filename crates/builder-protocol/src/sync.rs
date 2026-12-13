use crate::build::BuildAnswer;
use index::SyncResult;
use serde::{Deserialize, Serialize};

/// What a sync did, on the wire: `SyncResult`'s flags, counts, path lists (`failed` sorted, `added` and `modified` in
/// candidate order) and warnings field for field, its re-extraction as a `BuildAnswer`. Built only by
/// `From<&SyncResult>`, so the index types need no serde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncAnswer {
    pub success: bool,
    pub cancelled: bool,
    pub files_checked: usize,
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub removed: Vec<String>,
    pub unchanged: usize,
    pub failed: Vec<String>,
    pub nodes_removed: usize,
    pub edges_reattached: usize,
    pub references_resurrected: usize,
    pub extraction: BuildAnswer,
    pub warnings: Vec<String>,
}

impl From<&SyncResult> for SyncAnswer {
    /// Copies the flags, counts, path lists and warnings as they are; the re-extraction maps as a build does
    /// (`BuildAnswer::from`).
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
            nodes_removed: result.nodes_removed,
            edges_reattached: result.edges_reattached,
            references_resurrected: result.references_resurrected,
            extraction: BuildAnswer::from(&result.extraction),
            warnings: result.warnings.clone(),
        }
    }
}
