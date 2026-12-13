//! `find_nested_git_repos`: the git repos below a folder, found by a bounded breadth-first search.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use crate::classify_git_dir::classify_git_dir;
use crate::git_dir_kind::GitDirKind;
use source_files_ignore::defaults_only_ignore;
use source_files_paths::is_index_folder;
use ccvcslib::Vcs;

/// Folders searched below the start for nested `.git` roots.
const EMBEDDED_REPO_SEARCH_DEPTH: usize = 4;
/// Folders examined per search: a huge ignored data folder must never stall a scan.
const EMBEDDED_REPO_SEARCH_ENTRIES: usize = 2000;

/// The fork's `findNestedGitRepos`: the repos at or below `abs_dir`, as `rel_prefix` plus their path and a trailing
/// slash, each folder classified by `vcs`. The search stops at each repo root found (its own enumeration covers what
/// is below), skips worktrees, default-ignored folders (`node_modules` can hold `.git` from npm git dependencies) and
/// the index folders (`.ccting`, every `.ccting-*`, `.codegraph`, every `.codegraph-*`, and `folder`), and is capped
/// in depth and in folders examined.
pub(crate) fn find_nested_git_repos(
    vcs: &dyn Vcs,
    abs_dir: &Path,
    rel_prefix: &str,
    folder: &str,
) -> Vec<String> {
    let defaults = defaults_only_ignore();
    let mut found = Vec::new();
    let mut queue: VecDeque<(PathBuf, String, usize)> = VecDeque::from([(abs_dir.to_path_buf(), rel_prefix.into(), 0)]);
    let mut examined = 0;
    while let Some((abs, rel, depth)) = queue.pop_front() {
        examined += 1;
        if examined > EMBEDDED_REPO_SEARCH_ENTRIES {
            break;
        }
        match classify_git_dir(vcs, &abs) {
            GitDirKind::Worktree => continue,
            GitDirKind::Embedded => {
                found.push(rel);
                continue;
            }
            GitDirKind::None => {}
        }
        if depth >= EMBEDDED_REPO_SEARCH_DEPTH {
            continue;
        }
        let Ok(entries) = fs::read_dir(&abs) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) || name == ".git" || is_index_folder(&name, folder) {
                continue;
            }
            let child_rel = format!("{rel}{name}/");
            if !defaults.ignores(&child_rel) {
                queue.push_back((entry.path(), child_rel, depth + 1));
            }
        }
    }
    found
}
