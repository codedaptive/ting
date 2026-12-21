use super::WorkerJob;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WorkerRequest {
    Run { job: WorkerJob },
    Stop,
    Fit { fits: bool },
}
