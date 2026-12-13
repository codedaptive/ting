//! `TempDir`: the shared test folder (`::shared::test_support::TempDir`) with the store's index path.

use std::path::PathBuf;

use ::shared::test_support::TempDir as SharedTempDir;

/// A fresh folder for one test, removed when dropped; the folder itself is the shared `TempDir`.
pub struct TempDir(SharedTempDir);

impl TempDir {
    /// Create the folder; `label` names the test.
    pub fn new(label: &str) -> TempDir {
        TempDir(SharedTempDir::new(&format!("store-it-{label}")))
    }

    /// The index file inside the folder, `.ccting/ccting.db`.
    pub fn index(&self) -> PathBuf {
        self.0.join(".ccting").join("ccting.db")
    }
}
