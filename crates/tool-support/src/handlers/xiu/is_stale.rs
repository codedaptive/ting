use ::shared::{FileRecord, FileSource, FileSourceError};
use ::source_files::{hash_content, indexed_hash_input};
use std::path::Path;

pub fn is_stale(files: &dyn FileSource, record: Option<&FileRecord>, path: &Path) -> bool {
    let Some(record) = record else {
        return true;
    };
    if let Err(error) = files.symlink_metadata(path) {
        return matches!(error, FileSourceError::NotFound | FileSourceError::NotADirectory);
    }
    let Ok(metadata) = files.metadata(path) else {
        return false;
    };
    let mut unreadable = false;
    let text = indexed_hash_input(metadata.size, || {
        match files.read_file(path, u64::MAX).ok().and_then(|read| read.bytes) {
            Some(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            None => {
                unreadable = true;
                String::new()
            }
        }
    });
    !unreadable && hash_content(&text) != record.content_hash
}
