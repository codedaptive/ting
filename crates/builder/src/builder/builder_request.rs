use serde::{Deserialize, Deserializer, Serialize};

use crate::registry::ProjectKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum BuilderRequest {
    Ensure {
        id: u64,
        project_path: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "string_or_none")]
        anchor_root: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    SessionStart {
        id: u64,
        project_path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    SeedWorktree {
        id: u64,
        project_path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    CaughtUp {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    CheckFreshness {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Sync {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    SyncPaths {
        id: u64,
        root: String,
        paths: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    CatchUpLayer {
        id: u64,
        root: String,
        timeout_ms: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    CatchUpStart {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    LayerState {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        ask: bool,
    },
    Release {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    CleanUpQueue { id: u64 },
    RunMaintenance { id: u64 },
    QueueEmpty { id: u64 },
    Register {
        id: u64,
        root: String,
        base: String,
        kind: ProjectKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    QueuePlace {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        ask: bool,
    },
    Init {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Index {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        quiet: bool,
    },
    RemoveIndex {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
}

fn string_or_none<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_str().map(str::to_string))
}
