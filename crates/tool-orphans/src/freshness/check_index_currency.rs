use super::{is_inside_root, unsynced_files};
use ::shared::FileSource;
use ::source_files::{hash_content, indexed_hash_input, read_bounded_source_with};
use ::store::{FileReads, StoreError};
use ::tool_support::queries_shared::{ChangeStatus, ChangedFile};
use std::collections::HashMap;
use std::path::Path;

pub fn check_index_currency(
    reads: &dyn FileReads,
    files: &dyn FileSource,
    root: &Path,
    changed: &[ChangedFile],
) -> Result<Vec<String>, StoreError> {
    let mut stored = HashMap::new();
    for f in changed.iter().filter(|f| f.status != ChangeStatus::Deleted && is_inside_root(&f.path)) {
        if let Some(record) = reads.file_by_path(&f.path)? {
            stored.insert(f.path.as_str(), record.content_hash);
        }
    }
    Ok(unsynced_files(
        changed,
        &|rel| stored.get(rel).cloned(),
        &|rel| files.exists(&root.join(rel)),
        &|rel| indexed_hash_of(files, &root.join(rel)),
    ))
}

fn indexed_hash_of(files: &dyn FileSource, path: &Path) -> Option<String> {
    let source = read_bounded_source_with(files, path).ok()?;
    let text = indexed_hash_input(source.stat.size, || {
        String::from_utf8_lossy(source.bytes.as_deref().unwrap_or_default()).into_owned()
    });
    Some(hash_content(&text))
}
