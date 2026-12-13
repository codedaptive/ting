//! Repo-relative session focus mapped into one index's file paths.
//! No sibling test: the tests in crates/tessera/tests/tools/focus_prefixes.rs prove it over real git repositories.

use ::server_core_focus::focus::session_focus_entries;
use vcs_worktree::{canonical_with_missing_tail, root_by_stat};
use std::path::Path;

/// The fork's `focusPrefixesForIndex`: `None` means unfiltered, an empty list means no file of this index
/// lies in focus, otherwise the index-relative directory prefixes. A nested index still resolves entries
/// against its worktree's root; a linked worktree resolves against its own checkout, not the launcher's.
/// Canonicalization keeps missing tails and drops symlinks escaping the worktree, as `resolveFocusForRoot` does.
pub(crate) fn focus_prefixes_for_index(index_root: &Path, entries: &[String]) -> Option<Vec<String>> {
    let entries = session_focus_entries(entries);
    if entries.is_empty() {
        return None;
    }
    let root = canonical_with_missing_tail(index_root);
    // The worktree root comes from root_by_stat (ccvcslib's own_repository, file system only): no git
    // subprocess on a tool call.
    let worktree = root_by_stat(&shared_git::default_vcs(), &root).unwrap_or_else(|| root.clone());
    let mut directories = Vec::new();
    for entry in entries {
        let directory = canonical_with_missing_tail(&worktree.join(entry));
        if directory.starts_with(&worktree) && !directories.contains(&directory) {
            directories.push(directory);
        }
    }
    if directories.is_empty() {
        return None;
    }
    let mut prefixes = Vec::new();
    for directory in directories {
        if root.starts_with(&directory) {
            return None;
        }
        if let Ok(relative) = directory.strip_prefix(&root) {
            let prefix = relative.to_string_lossy().replace('\\', "/");
            if !prefixes.contains(&prefix) {
                prefixes.push(prefix);
            }
        }
    }
    Some(prefixes)
}
