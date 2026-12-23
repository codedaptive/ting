use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum WorkerJob {
    ColdBuild {
        id: String,
        root: PathBuf,
        folder: Option<String>,
        db_path: PathBuf,
        busy_timeout_ms: u64,
    },
}
