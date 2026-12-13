//! `DiskFake::new`.

use std::path::PathBuf;

use super::DiskFake;
use resolve_base_model::context::MemoryContext;

impl DiskFake {
    /// `files` are (path, content) pairs and `dirs` directories that exist without a file in them, paths relative to
    /// `root`; a path that leaves the root (`../`) can be read but never exists (`file_exists` false).
    pub fn new(root: &str, files: &[(&str, String)], dirs: &[&str]) -> DiskFake {
        let mut memory = MemoryContext::default();
        for (path, content) in files {
            memory.add_disk_file(path, content);
        }
        DiskFake {
            files: memory,
            dirs: dirs.iter().map(|dir| (*dir).to_string()).collect(),
            root: PathBuf::from(root),
        }
    }
}
