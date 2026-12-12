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
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        open: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Seed the worktree `project_path` is in from its nearest indexed sibling worktree, an explicit request that
    /// never queues a cold build; the reply's result is its `SeedOutcome`.
    SeedWorktree {
        id: u64,
        project_path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Answer once the root's first catch-up sync has run (ok or failed); at once when the root is not held.
    CaughtUp {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Sync a held root at sync priority; the reply's result is `{ "filesChanged": n, "sync": <SyncAnswer> }`, with
    /// `sync` absent and `n` 0 for a root another process owns.
    Sync {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Sync the named root-relative `paths` of a held root that the guard accepts, as one watch-sync job when any
    /// is accepted (none queues nothing); the reply's result is its `PathsSync`.
    SyncPaths {
        id: u64,
        root: String,
        paths: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Tessera's own op: run a catch-up of a held root and wait for it up to `timeout_ms` milliseconds; the reply's
    /// result is its `CatchUpOutcome`.
    CatchUpLayer {
        id: u64,
        root: String,
        timeout_ms: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Let go of a root: stop its watcher, wait out its running job, close its index, free `writer.pid`.
    Release {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Tessera's own queue cleanup op, not the fork's; the reply's result is `{ "removed": n }`.
    CleanUpQueue { id: u64 },
    /// Run a lowest-priority maintenance window; the reply's result is its ordered `MaintenanceReport`.
    RunMaintenance { id: u64 },
    /// Tessera's own op: register `root` over `base` as a `kind` layer (`kind` written as its string), dropping and
    /// rebuilding the index the registration replaces; the reply's result is the `RegisteredProject` record.
    Register {
        id: u64,
        root: String,
        base: String,
        kind: ProjectKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Tessera's own op: build the index of `root` when it has none, and answer when it is done; the reply's result
    /// is its `InitAnswer`.
    Init {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    /// Tessera's own op: rebuild the index of the initialized `root` from nothing and answer when it is done; the
    /// reply's result is its `BuildAnswer`. With `quiet` set, the rebuild neither writes nor removes the index
    /// folder's `errors.log`, as the CLI's `index --quiet`; it is left out of the line when false, and an absent
    /// `quiet` reads as false.
    Index {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        quiet: bool,
    },
    /// Tessera's own op: let go of `root` and delete its index folder; the reply's result is `{ "removed": bool }`.
    RemoveIndex {
        id: u64,
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
}

/// The fork's `typeof request.anchorRoot === 'string'`: a string is kept, any other JSON value is no anchor.
fn string_or_none<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_str().map(str::to_string))
}
