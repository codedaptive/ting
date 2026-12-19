use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "place", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum QueuePlace {
    Queued { jobs_ahead: u32 },
    Running,
    NotQueued,
    OlderFormat,
}
