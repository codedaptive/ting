use serde::{Deserialize, Serialize};

use super::BuildAnswer;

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
    pub not_read: Vec<String>,
    pub nodes_removed: usize,
    pub edges_reattached: usize,
    pub references_resurrected: usize,
    pub extraction: BuildAnswer,
    pub warnings: Vec<String>,
}
