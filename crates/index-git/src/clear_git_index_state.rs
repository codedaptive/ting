//! `clear_git_index_state`: make the index claim no commit and no dirty set.

use graph_data::status::INDEXED_AT_COMMIT_KEY;
use crate::indexed_dirty_paths_key::INDEXED_DIRTY_PATHS_KEY;
use graph_data::GraphError;
use graph_api::MetadataWrites;

/// Sets `INDEXED_AT_COMMIT_KEY` and `INDEXED_DIRTY_PATHS_KEY` to empty, stamped `updated_at`, so that until a finish
/// writes the pairs `finish_git_index_state` returns, the index claims no freshness it may not reach. A job that
/// writes rows calls it under its incomplete mark (server spec rule 56): it changes the recorded revision. Returns
/// the first write's error; the second key is then left as it was.
pub fn clear_git_index_state(store: &dyn MetadataWrites, updated_at: i64) -> Result<(), GraphError> {
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "", updated_at)?;
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, "", updated_at)
}
