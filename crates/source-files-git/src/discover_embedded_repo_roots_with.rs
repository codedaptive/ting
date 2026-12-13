//! `discover_embedded_repo_roots_with`: every embedded repo root below a root, as a given `Vcs` lists them.

use std::path::Path;

use source_files_ignore::build_default_ignore_with;
use crate::classify_git_dir::classify_git_dir;
use crate::git_dir_kind::GitDirKind;
use source_files_ignore::defaults_only_ignore;
use crate::find_ignored_embedded_repos::find_ignored_embedded_repos;
use crate::find_nested_git_repos::find_nested_git_repos;
use ::shared::GitignoreRules;
use crate::gitlink_embedded_repo_skipped::gitlink_embedded_repo_skipped;
use source_files_paths::normalize_path;
use source_files_ignore::optional_rules;
use source_files_paths::ScanConfig;
use ccvcslib::Vcs;

/// The body of `discover_embedded_repo_roots`, asking `vcs` for every listing and classification.
pub fn discover_embedded_repo_roots_with(
    vcs: &dyn Vcs,
    root: &Path,
    config: &ScanConfig,
) -> Vec<String> {
    if vcs.shared_store(root).is_err() {
        return Vec::new();
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let mut out = Vec::new();
    visit(vcs, root, "", include_ignored.as_ref(), &config.index_folder, &mut out);
    out
}

fn visit(
    vcs: &dyn Vcs,
    repo: &Path,
    prefix: &str,
    include_ignored: Option<&GitignoreRules>,
    folder: &str,
    out: &mut Vec<String>,
) {
    let defaults = defaults_only_ignore();
    let mut candidates = Vec::new();
    if let Ok(listing) = vcs.untracked_folders(repo) {
        for entry in &listing {
            if entry.ends_with('/') && !defaults.ignores(entry) {
                candidates.extend(find_nested_git_repos(vcs, &repo.join(entry), entry, folder));
            }
        }
    }
    if let Ok(nested) = vcs.nested_repositories(repo) {
        let repo_ignore = build_default_ignore_with(vcs, repo);
        for rel in nested {
            let rel_dir = if rel.ends_with('/') { rel.clone() } else { format!("{rel}/") };
            if !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(vcs, &repo.join(&rel)) == GitDirKind::Embedded
            {
                candidates.push(rel_dir);
            }
        }
    }
    candidates.extend(find_ignored_embedded_repos(vcs, repo, include_ignored, prefix, folder));
    for rel in candidates {
        let full = normalize_path(&format!("{prefix}{rel}"));
        out.push(full.clone());
        visit(vcs, &repo.join(&rel), &full, include_ignored, folder, out);
    }
}
