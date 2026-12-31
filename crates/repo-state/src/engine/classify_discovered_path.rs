use std::io::ErrorKind;
use std::path::Path;

use super::path_change::PathChange;
use super::stat_says_unchanged::stat_says_unchanged;
use ::source_files::{hash_content, stat_of, SourceStat};
use ::source_files::indexed_text;
use ::source_files::read_bounded_source;

pub(super) fn classify_discovered_path(
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    tracked_stat: Option<(SourceStat, i64)>,
    discovered: bool,
) -> PathChange {
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !discovered {
        return gone();
    }
    let absolute = root.join(path);
    if let (Some(_), Some((stat, indexed_at))) = (tracked_hash, tracked_stat) {
        if std::fs::metadata(&absolute).is_ok_and(|m| {
            m.is_file() && stat_says_unchanged(Some(stat), indexed_at, stat_of(&m, m.len()))
        }) {
            return PathChange::Unchanged;
        }
    }
    let source = match read_bounded_source(&absolute) {
        Ok(source) => source,
        Err(err) if err.kind() == ErrorKind::NotFound => return gone(),
        Err(err) => return PathChange::Unreadable(err.to_string()),
    };
    let Some(text) = indexed_text(path, &source) else {
        return gone();
    };
    match tracked_hash {
        None => PathChange::Added,
        Some(hash) if hash == hash_content(&text) => PathChange::Unchanged,
        Some(_) => PathChange::Modified,
    }
}
