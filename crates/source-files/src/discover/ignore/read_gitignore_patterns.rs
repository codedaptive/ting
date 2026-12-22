use std::path::Path;

use ::shared::FileSource;
use crate::is_valid_utf8;

pub(in crate::discover) fn read_gitignore_patterns(files: &dyn FileSource, path: &Path) -> Vec<String> {
    let Some(bytes) = files.read_file(path, u64::MAX).ok().and_then(|read| read.bytes) else {
        return Vec::new();
    };
    if bytes.contains(&0) || !is_valid_utf8(&bytes) {
        return Vec::new();
    }
    String::from_utf8_lossy(&bytes).lines().map(str::to_string).collect()
}
