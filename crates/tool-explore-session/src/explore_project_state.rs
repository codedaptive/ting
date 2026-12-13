//! One project's bounded detail and lifetime counters.
use crate::ExploreCallRecord;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreProjectState {
    pub project_root: String,
    pub call_count: u64,
    pub response_bytes: u64,
    pub calls: Vec<ExploreCallRecord>,
}
