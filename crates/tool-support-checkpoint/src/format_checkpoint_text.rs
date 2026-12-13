//! `format_checkpoint_text`: the checkpoint's text line (fork 4fdda779 checkpoint.ts:383-395).

use crate::{AnswerCheckpoint, Dirty};

/// `Checkpoint: head=<sha|none> dirty=<hash|none> pending=<n|unknown> fresh=<yes|no>`, plus a `Note:` line when
/// a wait was asked for (time was spent, the bound passed, or a sync failed) and the index is not fresh.
pub fn format_checkpoint_text(cp: &AnswerCheckpoint) -> String {
    let dirty = match &cp.dirty {
        Dirty::None => "none",
        Dirty::Hash(hash) => hash.as_str(),
    };
    let line = format!(
        "Checkpoint: head={} dirty={dirty} pending={} fresh={}",
        cp.head.as_deref().unwrap_or("none"),
        cp.pending.map_or_else(|| "unknown".to_string(), |n| n.to_string()),
        if cp.fresh { "yes" } else { "no" },
    );
    let wait_asked = cp.waited_ms > 0 || cp.timed_out || cp.sync_error.is_some();
    if cp.fresh || !wait_asked {
        return line;
    }
    let why = match &cp.sync_error {
        Some(error) => format!("the index could not be synced ({error})"),
        None => "the index did not catch up within the time bound".to_string(),
    };
    let count = match cp.pending {
        None => "an unknown number of files are".to_string(),
        Some(1) => "1 file is".to_string(),
        Some(n) => format!("{n} files are"),
    };
    format!("{line}\nNote: {why}; {count} pending, and this answer may not reflect them.")
}
