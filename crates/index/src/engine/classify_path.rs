//! `classify_path`: compare one path on disk with its record.

use std::fs;
use std::path::Path;

use ::repo_state::engine::path_change::PathChange;
use ::repo_state::engine::stat_says_unchanged;
use ::source_files::{hash_content, indexed_text, read_bounded_source, stat_of, SourceStat};

pub(crate) fn classify_path(
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    tracked_stat: Option<(SourceStat, i64)>,
    never_parsed: bool,
    in_scope: bool,
) -> PathChange {
    let full = root.join(path);
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !in_scope || !full.exists() {
        return gone();
    }
    if !never_parsed
        && tracked_stat.is_some_and(|(stat, indexed_at)| {
            fs::metadata(&full).is_ok_and(|metadata| {
                metadata.is_file() && stat_says_unchanged(Some(stat), indexed_at, stat_of(&metadata, metadata.len()))
            })
        })
    {
        return PathChange::Unchanged;
    }
    let source = match read_bounded_source(&full) {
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
