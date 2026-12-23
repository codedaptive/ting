use std::path::Path;

use super::{open_source, read_bounded_with};

pub fn read_scope_file(path: &Path) -> Option<Vec<u8>> {
    read_bounded_with(path, u64::MAX, open_source).ok()?.bytes
}
