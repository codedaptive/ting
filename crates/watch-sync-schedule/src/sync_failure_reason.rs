//! `sync_failure_reason`: the driver's degrade text for syncs that kept failing.

use ::shared::PROGRAM_NAME;

/// `failures` syncs in a row failed, the last with `error`. The fork's (`flush`) text, except that it names Ting
/// where the fork says CodeGraph and the command it names is `PROGRAM_NAME`'s.
pub(super) fn sync_failure_reason(failures: u32, error: &str) -> String {
    format!(
        "Ting auto-sync failed {failures} times in a row; auto-sync disabled. Run `{PROGRAM_NAME} sync` (or \
         install git sync hooks) to refresh the graph after changes. Last error: {error}"
    )
}
