use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderFreshness {
    /// The canonical root.
    pub root: String,
    pub watching: bool,
    #[serde(default)]
    pub caught_up: bool,
    pub degraded_reason: Option<String>,
    pub recovering: bool,
    pub pending_files: Vec<String>,
}
