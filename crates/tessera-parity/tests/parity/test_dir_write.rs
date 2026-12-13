//! `TestDir::write`.
use std::fs;

use crate::test_dir::TestDir;

impl TestDir {
    /// Writes `text` at `rel` below the folder, creating its folders.
    pub fn write(&self, rel: &str, text: &str) {
        let file = self.path.join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}
