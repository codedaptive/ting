//! The record in a writer lock.

use serde::{Deserialize, Serialize};

/// What `writer.pid` (or `rebuild.pid`) holds, as the fork's `WriterLockInfo` (same keys): the holder's pid,
/// why it holds it (`mode`: `builder`, `cold-build`, `seed`, `rebuild`; for messages only), when it took it
/// (ms since the epoch; 0 when an older record has none), whether it has caught up (`ready`), and its stamp:
/// its canonical project `root`, the `dev:ino` of the index folder and database it opened (`dir_id`, `db_id`,
/// both or neither) and its OS start time (`pid_start`). The stamp's fields are absent from records written
/// without them; pid liveness alone decides those.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterLockInfo {
    pub pid: u32,
    pub mode: String,
    #[serde(default)]
    pub started_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,
    /// The writer's canonical root when stamped. The copied-index rule exempts a matching project root
    /// and a recorded root whose current directory or database identity matches the selected identity;
    /// a detected reused PID is foreign regardless.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub db_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid_start: Option<String>,
}
