use crate::MemorySource;
use std::io;
use std::path::{Path, PathBuf};

impl MemorySource {
    /// Follow links in the root, intermediate directories and the final component.
    pub(super) fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        let mut path = path.to_owned();
        for _ in 0..=self.links.len() {
            if path.as_os_str().as_encoded_bytes().contains(&0) {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "path contains a NUL byte"));
            }
            let Some((link, target)) = path.ancestors().find_map(|p| self.links.get_key_value(p)) else {
                return Ok(path);
            };
            path = shared_paths::resolve_path(target, path.strip_prefix(link).unwrap());
        }
        Err(io::Error::other("symbolic link loop"))
    }
}
