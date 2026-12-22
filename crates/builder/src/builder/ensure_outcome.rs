use serde::{Deserialize, Serialize};

use super::UnbuiltDirectory;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EnsureOutcome {
    Ready { root: String },
    Building { root: String },
    Failed { message: String },
    #[serde(rename = "none")]
    NoIndex {
        #[serde(skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        unbuilt: Option<UnbuiltDirectory>,
    },
}
