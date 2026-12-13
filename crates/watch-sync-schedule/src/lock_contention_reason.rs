//! `lock_contention_reason`: the driver's degrade text for a writer lock held past the retry budget.

use ::shared::PROGRAM_NAME;

/// The fork's (`flush`) text, except that it names Ting where the fork says CodeGraph and the command it names is
/// `PROGRAM_NAME`'s (as the watcher's own texts in `watcher::degrade_reasons`).
pub(super) fn lock_contention_reason() -> String {
    format!(
        "Ting file lock held by another process past the retry budget; auto-sync disabled. Run \
         `{PROGRAM_NAME} sync` once the other writer finishes (or install git sync hooks) to refresh the graph."
    )
}
