//! `COLD_BUILD_FILES_PER_BATCH`: the transaction size of a cold build through `build_project_index`.

/// File bundles per store transaction in a cold build through `build_project_index` when the caller leaves
/// `files_per_batch` at 0: the store's advised bound for a bulk load (`docs/lanes/store.md`, "Bulk load"; its
/// Measurements table: 479 G instructions and 113 s at one file per batch, 241 G and 40 s at 200, for 200k nodes).
/// Syncs keep one file per transaction, so a reader never waits long behind an edit.
pub const COLD_BUILD_FILES_PER_BATCH: usize = 200;
