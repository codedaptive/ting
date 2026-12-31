use std::path::Path;

use ::repo_state::engine::path_change::PathChange;
use ::repo_state::engine::stat_says_unchanged;
use ::shared::{EntryKind, FileMetadata, FileSource, FileSourceError};
use ::source_files::{hash_content, indexed_text, read_bounded_source_with, SourceStat};

pub(crate) fn classify_path(
    files: &dyn FileSource,
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    tracked_stat: Option<(SourceStat, i64)>,
    never_parsed: bool,
    in_scope: bool,
) -> PathChange {
    let full = root.join(path);
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !in_scope {
        return gone();
    }
    match files.metadata(&full) {
        Ok(metadata) if metadata.kind == EntryKind::File => {
            if !never_parsed && matches_stat(&metadata, tracked_stat) {
                return PathChange::Unchanged;
            }
        }
        Ok(_) | Err(FileSourceError::NotAFile) => return PathChange::Unreadable(FileSourceError::NotAFile.to_string()),
        Err(_) => return gone(),
    }
    let source = match read_bounded_source_with(files, &full) {
        Ok(source) => source,
        Err(err) => return PathChange::Unreadable(err.to_string()),
    };
    let Some(text) = indexed_text(path, &source) else {
        return gone();
    };
    match tracked_hash {
        None => PathChange::Added,
        Some(hash) if hash != hash_content(&text) || never_parsed => PathChange::Modified,
        Some(_) if tracked_stat.is_some_and(|(stat, _)| stat != source.stat) => PathChange::Restat(source.stat),
        Some(_) => PathChange::Unchanged,
    }
}

fn matches_stat(metadata: &FileMetadata, tracked: Option<(SourceStat, i64)>) -> bool {
    let Some(((stat, indexed_at), modified_at)) = tracked.zip(metadata.modified_at) else {
        return false;
    };
    stat_says_unchanged(Some(stat), indexed_at, SourceStat { size: metadata.size, modified_at })
}
