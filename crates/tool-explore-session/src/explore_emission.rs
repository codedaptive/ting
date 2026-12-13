//! What one completed explore answer delivered.
use crate::ExploreFileEmission;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreEmission {
    pub project_root: String,
    pub query: String,
    pub files: Vec<ExploreFileEmission>,
    pub source_bytes: u64,
    pub response_bytes: u64,
}
