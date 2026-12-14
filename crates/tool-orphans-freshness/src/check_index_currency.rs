//! `check_index_currency`: the changed files whose content on disk the index has not caught up with.

use super::{is_inside_root, unsynced_files};
use ::source_model::{hash_content, indexed_hash_input};
use source_api::SourceRead;
use graph_data::GraphError;
use tool_orphans_model::OrphansStore;
use tool_support_diff::{ChangeStatus, ChangedFile};
use std::collections::HashMap;
use std::path::Path;

/// The fork's `checkIndexCurrency`: `unsynced_files` over the store's file records (`content_hash`), the files under
/// `root`, and each file's hash as the indexer computes it (`hash_content` of `indexed_hash_input`, the content read
/// with `read_bounded_source`, which follows a symlink wherever it points). The records are read first, for every
/// changed file that is not deleted and is inside the root; a failed read is the error.
pub fn check_index_currency(reads: &dyn OrphansStore, sources: &dyn SourceRead, root: &Path, files: &[ChangedFile]) -> Result<Vec<String>, GraphError> {
    let mut stored = HashMap::new();
    for f in files.iter().filter(|f| f.status != ChangeStatus::Deleted && is_inside_root(&f.path)) {
        if let Some(hash) = reads.indexed_hash(&f.path)? {
            stored.insert(f.path.as_str(), hash);
        }
    }
    Ok(unsynced_files(
        files,
        &|rel| stored.get(rel).cloned(),
        &|rel| sources.stat(&root.join(rel)).is_ok(),
        &|rel| indexed_hash_of(sources, &root.join(rel)),
    ))
}

/// The hash the index would store for the file at `path`, or `None` when it cannot be read.
fn indexed_hash_of(sources: &dyn SourceRead, path: &Path) -> Option<String> {
    let source = sources.read_bounded_source(path).ok()?;
    let text = indexed_hash_input(source.stat.size, || {
        String::from_utf8_lossy(source.bytes.as_deref().unwrap_or_default()).into_owned()
    });
    Some(hash_content(&text))
}
