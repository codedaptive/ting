use std::path::Path;

use ::source_files::{hash_content, indexed_text, read_bounded_source};

pub(super) fn disk_content_hash(folder: &Path, path: &str) -> Option<String> {
    let source = read_bounded_source(&folder.join(path)).ok()?;
    let text = indexed_text(path, &source)?;
    Some(hash_content(&text))
}
