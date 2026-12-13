//! Borrow the owning sync test folder as a path.

use std::ops::Deref;
use std::path::PathBuf;

use super::test_dir::TestDir;

impl Deref for TestDir {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.path
    }
}
