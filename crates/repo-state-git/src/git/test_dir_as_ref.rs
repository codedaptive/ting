//! Borrow a sync test folder for generic path APIs.

use std::path::Path;

use super::test_dir::TestDir;

impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}
