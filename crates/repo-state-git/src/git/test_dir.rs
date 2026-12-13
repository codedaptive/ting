//! An owning path for sync unit-test scratch folders.

use std::path::PathBuf;

use ::shared::test_support::TempDir;

/// A canonical scratch folder, removed with its contents on drop, including unwinding.
/// `path` can name a project inside the owned folder, leaving its sibling store outside discovery.
/// Declare the guard before the service, watcher or store using it: their teardown must precede removal.
pub struct TestDir {
    pub(super) _owner: TempDir,
    pub(super) path: PathBuf,
}
