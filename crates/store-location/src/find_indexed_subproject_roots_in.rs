//! `find_indexed_subproject_roots_in`: indexed sub-project roots beneath a workspace root, for a given data-folder
//! name (the fork's `findIndexedSubprojectRoots` and `SUBPROJECT_SCAN_SKIP` in `src/directory.ts`, with the folder
//! passed in rather than read from the environment).

use std::path::{Path, PathBuf};

use super::configured_index_dir_name::configured_index_dir_name;
use super::is_initialized_in::is_initialized_in;
use super::SubprojectScanOptions;

/// Heavy or irrelevant directory names the scan never descends into, in the fork's order.
const SUBPROJECT_SCAN_SKIP: [&str; 24] = [
    "node_modules",
    ".git",
    ".svn",
    ".hg",
    "dist",
    "build",
    "out",
    "target",
    "vendor",
    "bin",
    "obj",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".cache",
    "coverage",
    ".venv",
    "venv",
    "__pycache__",
    ".turbo",
    ".idea",
    ".vscode",
    "tmp",
    "temp",
];

/// Indexed sub-project roots beneath `root`, for a monorepo whose index lives in a child
/// (`packages/x/.ccting/`) rather than at the workspace root. Descent stops at the first indexed directory
/// on a branch, skips hidden and `SUBPROJECT_SCAN_SKIP` names and the data-folder name (`folder` trimmed and
/// validated, else `.ccting`), does not follow symlinks, and is bounded by `options`. Results are in
/// `read_dir` order; unreadable directories and entries are skipped.
///
/// A root the index gate refuses (`shared::sensitive_path::unsafe_index_root_reason`) yields nothing, so a
/// stray workspace manifest cannot enable scanning home or broader roots (#1454). `home` is the caller's home
/// directory, as the gate takes it; `None` skips the home and parent-of-home refusals and leaves only the
/// filesystem-root one, so a caller should pass `Some(home)`.
///
/// `folder` is the data-folder name as `CCTING_DIR` would carry it (see `is_initialized_in`); `None` is
/// the unset case (`database_path_in` gives the default name).
pub fn find_indexed_subproject_roots_in(
    root: &Path,
    home: Option<&Path>,
    options: SubprojectScanOptions,
    folder: Option<&str>,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if shared_paths::sensitive_path::unsafe_index_root_reason(root, home).is_none() {
        let skip = configured_index_dir_name(folder);
        walk(root, 1, options, folder, &skip, &mut out);
    }
    out
}

fn walk(
    dir: &Path,
    depth: usize,
    options: SubprojectScanOptions,
    folder: Option<&str>,
    skip: &str,
    out: &mut Vec<PathBuf>,
) {
    if out.len() >= options.max || depth > options.max_depth {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if out.len() >= options.max {
            return;
        }
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if text.starts_with('.') || text == skip || SUBPROJECT_SCAN_SKIP.contains(&text.as_ref()) {
            continue;
        }
        let child = dir.join(&name);
        if is_initialized_in(&child, folder) {
            out.push(child);
        } else {
            walk(&child, depth + 1, options, folder, skip, out);
        }
    }
}
