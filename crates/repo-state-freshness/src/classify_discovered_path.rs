//! `classify_discovered_path`: compare a status full-scan candidate with its indexed hash.

use std::io::ErrorKind;
use std::path::Path;

use super::path_change::PathChange;
use ::source_model::hash_content;
use ::source_model::indexed_text;
use source_api::SourceRead;

/// The fork's `getChangedFiles` full-scan fallback: discovery absence removes a tracked path. A discovered path
/// that is gone when read (`NotFound`) is removed when tracked and absent otherwise, as the fork's git fast path
/// treats a missing file; any other read failure is skipped as unreadable. A successfully read non-text candidate
/// removes a tracked path; other content is compared with the indexed hash using extraction's bounded-read and
/// decoding rules.
pub(super) fn classify_discovered_path(
    sources: &dyn SourceRead,
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    discovered: bool,
) -> PathChange {
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !discovered {
        return gone();
    }
    let source = match sources.read_bounded_source(&root.join(path)) {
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
