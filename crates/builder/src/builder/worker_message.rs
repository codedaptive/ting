use super::{BuildProgress, WorkerOutcome};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WorkerMessage {
    Progress { progress: BuildProgress },
    Reserve { estimate: u64, available: u64 },
    Release,
    Done { outcome: WorkerOutcome },
}
