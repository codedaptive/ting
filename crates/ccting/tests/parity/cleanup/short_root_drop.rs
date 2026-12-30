//! Removes the short alias symlink; the fixture root it points at is left to its TestDir.
use std::fs;

use super::ShortRoot;

impl Drop for ShortRoot {
    fn drop(&mut self) {
        fs::remove_file(&self.0).unwrap();
    }
}
