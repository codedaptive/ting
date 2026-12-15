//! `stamp_index_state`: how a full index run ended, as it leaves it in the store's metadata.

use index_status::index_state_value;
use index_data::IndexResult;
use index_status::{IndexState, INDEX_STATE_KEY};

/// The fork's end-of-index reconcile (`4fdda779`, `src/index.ts`:915-944): writes `INDEX_STATE_KEY` once through
/// `write`. `failed` when the run did not succeed; else `partial` when fewer files are accounted for than were
/// discovered (a shortfall means files were dropped silently); else `complete`. Tessera counts unsupported files
/// apart from skipped ones, so its accounted count is indexed + unsupported + skipped + errored. The fork's
/// `index_files_discovered` and `index_files_accounted` keys are not written: nothing in Tessera reads them.
pub fn stamp_index_state(result: &IndexResult<impl Sized>, write: &mut dyn FnMut(&str, &str)) {
    let accounted = result.files_indexed + result.files_unsupported + result.files_skipped + result.files_errored;
    let state = match (result.success, result.files_discovered > accounted) {
        (false, _) => IndexState::Failed,
        (true, true) => IndexState::Partial,
        (true, false) => IndexState::Complete,
    };
    write(INDEX_STATE_KEY, index_state_value(state));
}
