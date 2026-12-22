use std::path::Path;

use ::shared::FileSource;
use crate::discover::build_default_ignore_with;
use crate::discover::classify_git_dir;
use crate::discover::GitDirKind;
use crate::discover::defaults_only_ignore;
use crate::discover::find_ignored_embedded_repos;
use ::shared::GitignoreRules;
use crate::discover::gitlink_embedded_repo_skipped;
use crate::discover::has_git_or_index_part;
use crate::discover::normalize_path;
use crate::discover::UniquePaths;
use ccvcslib::Vcs;

pub(in crate::discover) fn collect_git_files(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    repo_dir: &Path,
    prefix: &str,
    paths: &mut UniquePaths,
    embedded_roots: &mut Vec<String>,
    include_ignored: Option<&GitignoreRules>,
    folder: &str,
) -> Option<()> {
    let listed = vcs.files(repo_dir).ok()?;
    for rel in listed.tracked.iter().filter(|rel| !has_git_or_index_part(rel, folder)) {
        paths.insert(normalize_path(&format!("{prefix}{rel}")));
    }

    let defaults = defaults_only_ignore();
    let mut embedded = Vec::new();
    for rel in listed.untracked.into_iter().filter(|rel| !has_git_or_index_part(rel, folder)) {
        if !rel.ends_with('/') {
            paths.insert(normalize_path(&format!("{prefix}{rel}")));
        } else if classify_git_dir(vcs, &repo_dir.join(&rel)) == GitDirKind::Embedded && !defaults.ignores(&rel) {
            embedded.push(rel);
        }
    }

    if !listed.nested.is_empty() {
        let repo_ignore = build_default_ignore_with(vcs, files, repo_dir);
        for rel in listed.nested {
            let rel_dir = if rel.ends_with('/') { rel } else { format!("{rel}/") };
            if !gitlink_embedded_repo_skipped(&rel_dir, prefix, &defaults, &repo_ignore, include_ignored)
                && classify_git_dir(vcs, &repo_dir.join(&rel_dir)) == GitDirKind::Embedded
            {
                embedded.push(rel_dir);
            }
        }
    }
    embedded.extend(find_ignored_embedded_repos(vcs, files, repo_dir, include_ignored, prefix, folder));
    embedded.retain(|rel| !has_git_or_index_part(rel, folder));

    for rel in embedded {
        let child_prefix = format!("{prefix}{rel}");
        embedded_roots.push(normalize_path(&child_prefix));
        collect_git_files(vcs, files, &repo_dir.join(&rel), &child_prefix, paths, embedded_roots, include_ignored, folder)?;
    }
    Some(())
}
