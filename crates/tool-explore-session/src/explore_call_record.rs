//! A retained emission and its monotonic project-local call index.
use crate::ExploreEmission;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreCallRecord {
    pub index: u64,
    #[serde(flatten)]
    pub emission: ExploreEmission,
}
