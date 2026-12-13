//! `GoPackageReader::new`.

use std::cell::RefCell;
use std::collections::HashMap;

use super::go_package_reader::GoPackageReader;

impl GoPackageReader {
    /// A reader for files under `project_root`.
    pub fn new(project_root: &std::path::Path) -> GoPackageReader {
        GoPackageReader {
            root: project_root.to_path_buf(),
            cache: RefCell::new(HashMap::new()),
        }
    }
}
