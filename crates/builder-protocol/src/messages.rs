use crate::progress::BuildProgress;
use serde::{Deserialize, Serialize};

/// A reply or a push, written as the bare message (the fork's `BuilderToServer` union): a message with an `id` is a
/// reply, one without is a push (the fork's `isReply`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BuilderToServer {
    Reply(BuilderReply),
    Push(BuilderPush),
}

impl BuilderToServer {
    /// The message as one line of JSON, newline-terminated (a string inside it carries its newlines escaped).
    pub fn to_line(&self) -> String {
        let mut line = serde_json::to_string(self).unwrap_or_default();
        line.push('\n');
        line
    }
}

/// `{ "id", "ok": true, "result" }` or `{ "id", "ok": false, "error", "errorName" }`, the fork's two shapes in one
/// type. `result` is absent for a request whose answer is nothing (`caughtUp`, `release`). `error_name` is the fork's
/// error class name, which its client turns back into the error: `LockUnavailableError` when another writer holds the
/// index, `NotHeldError` for a root the builder does not hold, `Error` for any other failure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderReply {
    pub id: u64,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_name: Option<String>,
}

/// `ready` once, when the builder can take requests; `freshness` whenever a held root's watcher state or pending set
/// changed; `released` when the builder let a root go on its own account; `progress` while the cold build of an
/// `init` or `index` runs, one kept report (`ProgressThinning`) of that build for each such request waiting on it,
/// before that request's reply. `freshness` and `released` carry the index folder of the hold they are about (SPEC
/// rule 39), left out of the line when `None`, the default folder; an absent or null `folder` reads as `None`.
/// `progress` names its request as `request`, never `id`: a message with an `id` reads as a reply (`BuilderToServer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum BuilderPush {
    Ready {
        pid: u32,
    },
    Freshness {
        state: BuilderFreshness,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Released {
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Progress {
        request: u64,
        progress: BuildProgress,
    },
}

/// The fork's `BuilderFreshness` (`src/extensions/host/builder/client.ts`), pushed to the server whenever it
/// changes: whether the root is watched, why auto-sync is off when it is (`null` when fine), whether a re-armed
/// watcher still owes its full catch-up, and the root-relative files changed on disk that no sync has covered yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderFreshness {
    /// The canonical root.
    pub root: String,
    pub watching: bool,
    pub degraded_reason: Option<String>,
    pub recovering: bool,
    pub pending_files: Vec<String>,
}
