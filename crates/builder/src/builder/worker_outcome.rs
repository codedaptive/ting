use super::WorkerBuilt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WorkerOutcome {
    Built { result: WorkerBuilt },
    Failed { message: String, warnings: Vec<String> },
}
