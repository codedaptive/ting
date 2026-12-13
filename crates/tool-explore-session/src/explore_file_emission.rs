//! Source actually delivered for one project-relative file.
use crate::ExploreLineRange;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreFileEmission {
    pub path: String,
    pub ranges: Vec<ExploreLineRange>,
    /// UTF-16 source characters, excluding headers and fences, as in the fork.
    pub bytes: u64,
    pub fingerprint: Option<String>,
    pub ranges_truncated: bool,
}
