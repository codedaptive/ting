//! `classify_path`: compare one path on disk with its record.

use std::fs;
use std::path::Path;

use ::repo_state_candidates::path_change::PathChange;
use ::source_data::SourceStat;
use ::source_files_limits::{read_bounded_source, stat_of};
use ::source_model::{hash_content, indexed_text};

/// The fork's per-path reconcile in `sync` for `root`/`path`: `tracked_hash` is the stored content hash (`None` when
/// not indexed), `tracked_stat` its optional size and whole-ms mtime, `never_parsed` whether its grammar failed
/// to load or its extraction was cancelled, and `in_scope` whether discovery would index it. Out-of-scope or missing paths are `Removed` when
/// tracked, else `Absent`, before any stat pre-filter.
///
/// A regular file whose stat matches a recorded nonzero mtime is `Unchanged` without reading or hashing
/// (`4fdda779`, `src/extraction/index.ts`:3976-3991), unless `never_parsed`: a grammar-load failure or a cancelled extraction holds
/// no parse of these bytes, so it skips the pre-filter and matching content is still `Modified` (:3970-3982, :4022).
/// Rows with a real parse error are deterministic and are not retried. An edit preserving both size and whole-ms
/// mtime is otherwise missed: the fork's accepted blind spot. Metadata failures and non-files fall through to reading.
/// Otherwise read as extraction does (`read_bounded_source`, `indexed_text`: an oversize file hashes as its size
/// stamp, unread). An untracked file is `Added`, a differing hash is `Modified`; a matching hash is `Restat` only
/// when a supplied stat differs from the one read (:4029-4032), otherwise `Unchanged`. A file that is not text to
/// index (an MPEG transport stream named `.ts`) is `Removed` when tracked, else `Absent`; read failures are
/// `Unreadable`, keeping its rows.
pub(super) fn classify_path(
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    tracked_stat: Option<SourceStat>,
    never_parsed: bool,
    in_scope: bool,
) -> PathChange {
    let full = root.join(path);
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !in_scope || !full.exists() {
        return gone();
    }
    if !never_parsed && tracked_stat.filter(|stat| stat.modified_at != 0).is_some_and(|stat| {
        fs::metadata(&full).is_ok_and(|metadata| metadata.is_file() && stat_of(&metadata, metadata.len()) == stat)
    }) {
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
        Some(_) if tracked_stat.is_some_and(|stat| stat != source.stat) => PathChange::Restat(source.stat),
        Some(_) => PathChange::Unchanged,
    }
}
