//! `search_sidecar_path`: where the search sidecar of an index is.

use std::path::{Path, PathBuf};

/// The sidecar's file name. It sits beside the store's index file (`::store::location::DATABASE_FILENAME`),
/// so discarding a project's data folder discards both.
const SEARCH_SIDECAR_FILENAME: &str = "ccting-search.db";

/// The search sidecar of the index at `db_path`: `ccting-search.db` in the same folder. The sidecar's tier files
/// (`delta_path`, `base_path`) are named beside it.
pub fn search_sidecar_path(db_path: &Path) -> PathBuf {
    db_path.with_file_name(SEARCH_SIDECAR_FILENAME)
}
