//! `TestDir::read`.
use std::fs;

use crate::test_dir::TestDir;

impl TestDir {
    /// The text of the file at `rel` below the folder.
    pub fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.path.join(rel)).unwrap()
    }
}
