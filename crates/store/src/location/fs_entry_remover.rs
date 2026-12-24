use std::io;
use std::path::Path;

use super::EntryRemover;

pub struct FsEntryRemover;

impl EntryRemover for FsEntryRemover {
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_dir(path)
    }
}
