use std::path::Path;

use super::FileSource;

pub fn read_text(source: &dyn FileSource, path: &Path, limit: u64) -> Option<String> {
    String::from_utf8(source.read_file(path, limit).ok()?.bytes?).ok()
}
