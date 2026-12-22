use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use ::shared::{EntryKind, FileSource};
use crate::discover::classify_git_dir;
use crate::discover::GitDirKind;
use crate::discover::defaults_only_ignore;
use crate::discover::is_index_folder;
use ccvcslib::Vcs;

const EMBEDDED_REPO_SEARCH_DEPTH: usize = 4;
const EMBEDDED_REPO_SEARCH_ENTRIES: usize = 2000;

pub(in crate::discover) fn find_nested_git_repos(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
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
        let Ok(listing) = files.list_directory(&abs) else {
            continue;
        };
        for entry in listing.entries {
            let name = entry.name;
            if entry.kind != EntryKind::Directory || name == ".git" || is_index_folder(&name, folder) {
                continue;
            }
            let child_rel = format!("{rel}{name}/");
            if !defaults.ignores(&child_rel) {
                queue.push_back((abs.join(&name), child_rel, depth + 1));
            }
        }
    }
    found
}
