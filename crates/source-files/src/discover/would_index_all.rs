use std::path::Path;

use crate::discover::{would_index_all_with, IndexAnswer, ScanConfig};

pub fn would_index_all<P: AsRef<Path>>(root: &Path, paths: &[P], config: &ScanConfig) -> Vec<IndexAnswer> {
    would_index_all_with(&crate::DiskFileSource, root, paths, config)
}
