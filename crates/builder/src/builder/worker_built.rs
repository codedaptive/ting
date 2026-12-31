use super::BuildAnswer;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerBuilt {
    pub(super) answer: BuildAnswer,
    pub(super) not_run_reason: Option<String>,
}
