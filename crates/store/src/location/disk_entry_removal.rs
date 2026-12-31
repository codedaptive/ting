use std::io;
use std::path::Path;

use super::EntryRemoval;

pub struct DiskEntryRemoval;

impl EntryRemoval for DiskEntryRemoval {
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_dir(path)
    }
}
