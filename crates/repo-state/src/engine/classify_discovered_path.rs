use std::path::Path;

use super::content_memo::ContentMemo;
use super::disk_content_hash::{disk_content_hash, DiskContent};
use super::path_change::PathChange;
use super::stat_says_unchanged;
use ::source_files::{stat_of, SourceStat};

pub(super) fn classify_discovered_path(
    root: &Path,
    path: &str,
    tracked_hash: Option<&str>,
    tracked_stat: Option<(SourceStat, i64)>,
    discovered: bool,
) -> PathChange {
    DiskContent::classify(root, path, tracked_hash, tracked_stat, discovered, None).0
}

impl DiskContent {
    pub(super) fn classify(
        root: &Path,
        path: &str,
        tracked_hash: Option<&str>,
        tracked_stat: Option<(SourceStat, i64)>,
        discovered: bool,
        memo: Option<&ContentMemo>,
    ) -> (PathChange, Option<Self>) {
        let gone = if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
        if !discovered {
            return (gone, None);
        }
        let current = std::fs::metadata(root.join(path)).ok().filter(|m| m.is_file())
            .map(|m| stat_of(&m, m.len()));
        if let (Some(_), Some((stat, indexed_at)), Some(now)) = (tracked_hash, tracked_stat, current) {
            if stat_says_unchanged(Some(stat), indexed_at, now) {
                return (PathChange::Unchanged, None);
            }
        }
        let cached = current.and_then(|now| memo?.lookup(path, now));
        let content = match cached.cloned().map_or_else(|| disk_content_hash(root, path), |c| Ok(Some(c))) {
            Ok(Some(content)) => content,
            Ok(None) => return (gone, None),
            Err(message) => return (PathChange::Unreadable(message), None),
        };
        let change = match (tracked_hash, content.hash.as_deref()) {
            (_, None) => gone,
            (None, Some(_)) => PathChange::Added,
            (Some(old), Some(new)) if old == new => PathChange::Unchanged,
            _ => PathChange::Modified,
        };
        (change, Some(content))
    }
}
