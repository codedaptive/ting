use serde::{Deserialize, Serialize};

use super::KeptIndexEntry;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexRemoval {
    pub removed: bool,
    pub kept: Vec<KeptIndexEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unlinked: Vec<String>,
}
