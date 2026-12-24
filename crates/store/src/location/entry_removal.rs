use std::io;
use std::path::Path;

pub trait EntryRemoval {
    fn remove_file(&self, path: &Path) -> io::Result<()>;
    fn remove_dir(&self, path: &Path) -> io::Result<()>;
}
