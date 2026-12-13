//! Keep ownership of a scratch tree while borrowing a project inside it.

use super::test_dir::TestDir;

impl TestDir {
    /// Point at an existing child folder; the guard still removes the whole scratch tree.
    pub fn subdir(mut self, name: &str) -> Self {
        self.path.push(name);
        self
    }
}
