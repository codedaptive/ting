//! `index_path`: where the store's index file goes inside a test's temp folder.

use std::path::PathBuf;

use ::shared::test_support::TempDir;

/// The index file (`DATABASE_FILENAME`) in the default index folder (`DEFAULT_INDEX_DIR`) inside `dir`, where a
/// project's index lives.
pub fn index_path(dir: &TempDir) -> PathBuf {
    dir.join(::store::location::DEFAULT_INDEX_DIR)
        .join(::store::location::DATABASE_FILENAME)
}
