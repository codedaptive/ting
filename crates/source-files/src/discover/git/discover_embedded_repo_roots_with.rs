use std::path::Path;

use ::shared::FileSource;
use crate::discover::build_default_ignore_with;
use crate::discover::classify_git_dir;
use crate::discover::GitDirKind;
use crate::discover::defaults_only_ignore;
use crate::discover::find_ignored_embedded_repos;
use crate::discover::find_nested_git_repos;
use ::shared::GitignoreRules;
use crate::discover::gitlink_embedded_repo_skipped;
use crate::discover::normalize_path;
use crate::discover::optional_rules;
use crate::discover::ScanConfig;
use ccvcslib::Vcs;

pub(in crate::discover) fn discover_embedded_repo_roots_with(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
) -> Vec<String> {
    if vcs.shared_store(root).is_err() {
        return Vec::new();
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let mut out = Vec::new();
    visit(vcs, files, root, "", include_ignored.as_ref(), &config.index_folder, &mut out);
    out
}

fn visit(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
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
            let entry = entry.to_string_lossy();
            if entry.ends_with('/') && !defaults.ignores(&entry) {
                candidates.extend(find_nested_git_repos(vcs, files, &repo.join(&*entry), &entry, folder));
            }
        }
    }
    if let Ok(nested) = vcs.nested_repositories(repo) {
        let repo_ignore = build_default_ignore_with(vcs, files, repo);
        for rel in nested {
            let rel = rel.to_string_lossy().into_owned();
            let rel_dir = if rel.ends_with('/') { rel.clone() } else { format!("{rel}/") };
            if !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(vcs, &repo.join(&rel)) == GitDirKind::Embedded
            {
                candidates.push(rel_dir);
            }
        }
    }
    candidates.extend(find_ignored_embedded_repos(vcs, files, repo, include_ignored, prefix, folder).unwrap_or_default());
    for rel in candidates {
        let full = normalize_path(&format!("{prefix}{rel}"));
        out.push(full.clone());
        visit(vcs, files, &repo.join(&rel), &full, include_ignored, folder, out);
    }
}
