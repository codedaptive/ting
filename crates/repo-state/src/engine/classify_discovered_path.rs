use std::io::ErrorKind;
use std::path::Path;

use super::path_change::PathChange;
use ::source_files::hash_content;
use ::source_files::indexed_text;
use ::source_files::read_bounded_source;

pub(super) fn classify_discovered_path(
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    discovered: bool,
) -> PathChange {
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !discovered {
        return gone();
    }
    let source = match read_bounded_source(&root.join(path)) {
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
