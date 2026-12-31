use super::{is_inside_root, unsynced_files};
use ::shared::FileSource;
use ::source_files::{hash_content, indexed_hash_input, read_bounded_source_with};
use ::store::{FileReads, StoreError};
use ::tool_support::folder::{sparse_read_of, SparseRead, SparseTop, Unread};
use ::tool_support::queries_shared::{ChangeStatus, ChangedFile};
use std::collections::HashMap;
use std::path::Path;
use vcs::Vcs;

pub fn check_index_currency(
    reads: &dyn FileReads,
    files: &dyn FileSource,
    root: &Path,
    changed: &[ChangedFile],
    vcs: &dyn Vcs,
    top: &SparseTop,
) -> Result<(Vec<String>, Vec<String>), StoreError> {
    let mut stored = HashMap::new();
    let mut unread = Vec::new();
    for f in changed
        .iter()
        .filter(|f| f.status != ChangeStatus::Deleted && is_inside_root(&f.path))
    {
        match sparse_read_of(vcs, top, &f.path, false) {
            SparseRead::Disk => {
                if let Some(record) = reads.file_by_path(&f.path)? {
                    stored.insert(f.path.as_str(), record.content_hash);
                }
            }
            SparseRead::Unread(Unread::Unknown) | SparseRead::View(Unread::Unknown) => {
                unread.push(f.path.clone())
            }
            SparseRead::Unread(Unread::LeftOut) | SparseRead::View(Unread::LeftOut) => {}
        }
    }
    let unsynced = unsynced_files(
        changed,
        &|rel| stored.get(rel).cloned(),
        &|rel| files.exists(&root.join(rel)),
        &|rel| indexed_hash_of(files, &root.join(rel)),
    );
    Ok((unsynced, unread))
}

fn indexed_hash_of(files: &dyn FileSource, path: &Path) -> Option<String> {
    let source = read_bounded_source_with(files, path).ok()?;
    let text = indexed_hash_input(source.stat.size, || {
        String::from_utf8_lossy(source.bytes.as_deref().unwrap_or_default()).into_owned()
    });
    Some(hash_content(&text))
}
