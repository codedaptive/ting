//! `detect_harnesses`: the harnesses whose config is in the home directory.

use super::harness::Harness;
use std::path::Path;

/// Claude when `~/.claude.json` or `~/.claude` exists, Codex for `~/.codex`, Cursor for `~/.cursor`, in that order.
/// Only the home directory is looked at, so a run with a fake home sees nothing of the machine's own apps.
pub fn detect_harnesses(home: &Path) -> Vec<Harness> {
    Harness::ALL
        .into_iter()
        .filter(|harness| {
            let marks: &[&str] = match harness {
                Harness::Claude => &[".claude.json", ".claude"],
                Harness::Codex => &[".codex"],
                Harness::Cursor => &[".cursor"],
            };
            marks.iter().any(|mark| home.join(mark).exists())
        })
        .collect()
}
