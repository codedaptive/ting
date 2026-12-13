//! `collect_git_files`: the git-visible files of a repo and of the repos embedded in it.

use std::path::Path;

use crate::classify_git_dir::classify_git_dir;
use crate::find_ignored_embedded_repos::find_ignored_embedded_repos;
use crate::git_dir_kind::GitDirKind;
use ccvcslib::Vcs;
use shared_files::GitignoreRules;
use source_data::UniquePaths;
use source_files_ignore::build_default_ignore_with;
use source_model::defaults_only_ignore;
use source_model::gitlink_embedded_repo_skipped;
use source_model::has_git_or_index_part;
use source_model::normalize_path;

/// The fork's `collectGitFiles`: adds to `files`, each path prefixed with `prefix` so it stays relative to the scan
/// root, the tracked files of `repo_dir` (active submodules expanded) and its untracked, not-ignored files; then
/// recurses into the repos embedded in it, recording each root in `embedded_roots`: an untracked nested clone (git
/// lists it as one `dir/` entry and will not descend), a tracked gitlink with a checkout on disk that
/// `--recurse-submodules` left unexpanded (`git add`ed without `.gitmodules`, or an inactive submodule) unless the
/// scope rules skip it, and the repos the project opted in under ignored folders. Worktrees and default-ignored
/// places are never entered; listed paths, embedded repos and the search for ignored repos skip `.git`, `.ccting`,
/// every `.ccting-*`, `.codegraph`, every `.codegraph-*` folder and the index folder `folder` names. `vcs` lists and
/// classifies. `None` when a git listing fails, which sends the caller to the directory walk.
pub fn collect_git_files(
    vcs: &dyn Vcs,
    repo_dir: &Path,
    prefix: &str,
    files: &mut UniquePaths,
    embedded_roots: &mut Vec<String>,
    include_ignored: Option<&GitignoreRules>,
    folder: &str,
) -> Option<()> {
    let listed = vcs.files(repo_dir).ok()?;
    for rel in listed.tracked.iter().filter(|rel| !has_git_or_index_part(rel, folder)) {
        files.insert(normalize_path(&format!("{prefix}{rel}")));
    }

    let defaults = defaults_only_ignore();
    let mut embedded = Vec::new();
    for rel in listed
        .untracked
        .into_iter()
        .filter(|rel| !has_git_or_index_part(rel, folder))
    {
        if !rel.ends_with('/') {
            files.insert(normalize_path(&format!("{prefix}{rel}")));
        } else if classify_git_dir(vcs, &repo_dir.join(&rel)) == GitDirKind::Embedded && !defaults.ignores(&rel) {
            embedded.push(rel);
        }
    }

    if !listed.nested.is_empty() {
        let repo_ignore = build_default_ignore_with(vcs, repo_dir);
        for rel in listed.nested {
            let rel_dir = if rel.ends_with('/') { rel } else { format!("{rel}/") };
            if !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(vcs, &repo_dir.join(&rel_dir)) == GitDirKind::Embedded
            {
                embedded.push(rel_dir);
            }
        }
    }
    embedded.extend(find_ignored_embedded_repos(
        vcs,
        repo_dir,
        include_ignored,
        prefix,
        folder,
    ));
    embedded.retain(|rel| !has_git_or_index_part(rel, folder));

    for rel in embedded {
        let child_prefix = format!("{prefix}{rel}");
        embedded_roots.push(normalize_path(&child_prefix));
        collect_git_files(
            vcs,
            &repo_dir.join(&rel),
            &child_prefix,
            files,
            embedded_roots,
            include_ignored,
            folder,
        )?;
    }
    Some(())
}
