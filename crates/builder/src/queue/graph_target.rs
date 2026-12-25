use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GraphTarget {
    pub repository: String,
    pub dir: String,
    pub branch: String,
    pub commit: String,
    pub parent: Option<String>,
    pub scope_digest: String,
}
