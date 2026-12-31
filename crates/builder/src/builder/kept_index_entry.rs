use serde::{Deserialize, Serialize};

use super::KeptIndexReason;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptIndexEntry {
    pub path: String,
    pub reason: KeptIndexReason,
}
