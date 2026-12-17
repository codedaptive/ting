//! `GoPackageReader::package_of`: the package one file declares.

use std::fs::File;
use std::io::Read;

use graph_disk::path_within_root;

use shared_files::go_package_clause;
use super::go_package_reader::GoPackageReader;

/// Enough of a file to get past any license header and build tags.
const HEAD_BYTES: u64 = 8192;

impl GoPackageReader {
    /// The package `file_path` (project-relative) declares, from its first 8192 bytes; `None` when the path is
    /// outside the root or the file cannot be read, so a package qualifier does not match it. Cached per path.
    pub fn package_of(&self, file_path: &str) -> Option<String> {
        if let Some(hit) = self.cache.borrow().get(file_path) {
            return hit.clone();
        }
        let package = path_within_root(&self.root, file_path).and_then(|path| {
            let mut head = Vec::new();
            File::open(path)
                .ok()?
                .take(HEAD_BYTES)
                .read_to_end(&mut head)
                .ok()?;
            go_package_clause(&String::from_utf8_lossy(&head))
        });
        self.cache
            .borrow_mut()
            .insert(file_path.to_string(), package.clone());
        package
    }
}
