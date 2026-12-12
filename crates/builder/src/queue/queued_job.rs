use serde::{Deserialize, Serialize};

use super::JobKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedJob {
    #[serde(skip)]
    pub id: String,
    pub kind: JobKind,
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_roots: Vec<String>,
    #[serde(default)]
    pub attempt: u32,
    #[serde(default)]
    pub not_before_ms: u64,
    #[serde(default, skip_serializing_if = "is_large")]
    pub size: super::BuildSize,
}

fn is_large(size: &super::BuildSize) -> bool {
    *size == super::BuildSize::Large
}
