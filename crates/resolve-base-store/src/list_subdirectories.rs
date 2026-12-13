//! `list_subdirectories`: the names of a directory's immediate subdirectories.

use std::path::Path;
use resolve_base_disk::{is_within_dir, sorted_utf8_names};
use std::path::PathBuf;
use resolve_base_paths::lexical_normalize;


/// The names of the immediate subdirectories of `dir` (a link to a directory counts), sorted by
/// `sorted_utf8_names`; empty when `dir` is missing or not a directory. A name that is not UTF-8 is left out.
pub(super) fn list_subdirectories(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    sorted_utf8_names(
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name()),
    )
}

/// Whether `path` names a file or a directory under `root`. A path that leaves the root lexically is never one
/// (#1631); symlinks are not resolved, so an in-root link to an outside entry counts (#935); a directory counts
/// because the fork probes with `existsSync` (index.ts:1041), not a file-only stat.
pub(super) fn disk_entry_exists(root: &Path, path: &str) -> bool {
    lexical_path_within_root(root, path).is_some_and(|p| p.exists())
}

/// The root joined with `path` (an absolute `path` replaces the root) and normalized by `lexical_normalize`, when it
/// is the normalized root itself or lies under it by whole components (`/r2/x` is not under `/r`); `None` when it
/// escapes. On Windows the containment test ignores case, as the fork's `isWithinDir` does on win32; the path is
/// returned in its own case.
///
/// Purely lexical: no filesystem call, so a symlink is not followed. The fork's resolution `fileExists` probe
/// (resolution/index.ts:1015-1045, #1631) uses it because it is a per-candidate hot path where the realpath check
/// cost ~70x, and because indexing follows in-root symlinks whose targets are outside the root (#935); only a `..`
/// escape is refused. Both sides are normalized, so a relative root behaves as an absolute one.
pub(super) fn lexical_path_within_root(root: &Path, path: &str) -> Option<PathBuf> {
    let root = lexical_normalize(root);
    let resolved = lexical_normalize(&root.join(path));
    is_within_dir(&resolved, &root, cfg!(windows)).then_some(resolved)
}
