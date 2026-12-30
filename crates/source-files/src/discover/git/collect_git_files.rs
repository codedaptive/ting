use std::path::{Path, PathBuf};

use super::{git_unnamed_entry, GitFileScan};
use crate::discover::{
    build_default_ignore_with, classify_git_dir, defaults_only_ignore, find_ignored_embedded_repos,
    gitlink_embedded_repo_skipped, has_git_or_index_part, normalize_path, DefaultIgnore, GitDirKind,
};

pub(in crate::discover) fn collect_git_files(scan: &mut GitFileScan<'_>, repo_dir: &Path, prefix: &str) -> Option<()> {
    collect_repo(scan, repo_dir, prefix)?;
    scan.unnamed.sort_by(|a, b| a.raw.cmp(&b.raw));
    scan.unnamed.dedup_by(|a, b| a.raw == b.raw);
    Some(())
}

fn collect_repo(scan: &mut GitFileScan<'_>, repo_dir: &Path, prefix: &str) -> Option<()> {
    let GitFileScan { vcs, files, include_ignored, folder, .. } = *scan;
    let listed = vcs.files(repo_dir).ok()?;
    let allowed = |rel: &PathBuf| !has_git_or_index_part(&rel.to_string_lossy(), folder);
    let mut embedded = Vec::new();
    for rel in listed.tracked.into_iter().filter(allowed) {
        add_entry(scan, repo_dir, prefix, &rel, false, &mut embedded);
    }
    let defaults = defaults_only_ignore();
    for rel in listed.untracked.into_iter().filter(allowed) {
        let directory = rel.as_os_str().as_encoded_bytes().ends_with(b"/");
        if directory
            && (classify_git_dir(vcs, &repo_dir.join(&rel)) != GitDirKind::Embedded
                || defaults.ignores(&rel.to_string_lossy()))
        {
            continue;
        }
        add_entry(scan, repo_dir, prefix, &rel, directory, &mut embedded);
    }
    if !listed.nested.is_empty() {
        collect_nested(scan, repo_dir, prefix, listed.nested, &defaults, &mut embedded);
    }
    embedded.extend(find_ignored_embedded_repos(vcs, files, repo_dir, include_ignored, prefix, folder)?);
    for rel in embedded.into_iter().filter(|rel| !has_git_or_index_part(rel, folder)) {
        let child_prefix = format!("{prefix}{rel}");
        scan.embedded_roots.push(normalize_path(&child_prefix));
        collect_repo(scan, &repo_dir.join(&rel), &child_prefix)?;
    }
    Some(())
}

fn collect_nested(
    scan: &mut GitFileScan<'_>,
    repo_dir: &Path,
    prefix: &str,
    nested: Vec<PathBuf>,
    defaults: &DefaultIgnore,
    embedded: &mut Vec<String>,
) {
    let repo_ignore = build_default_ignore_with(scan.vcs, scan.files, repo_dir);
    for mut rel in nested {
        if !rel.as_os_str().as_encoded_bytes().ends_with(b"/") {
            rel.as_mut_os_string().push("/");
        }
        let rel_dir = rel.to_string_lossy();
        if has_git_or_index_part(&rel_dir, scan.folder)
            || gitlink_embedded_repo_skipped(&rel_dir, prefix, defaults, &repo_ignore, scan.include_ignored)
            || classify_git_dir(scan.vcs, &repo_dir.join(&rel)) != GitDirKind::Embedded
        {
            continue;
        }
        add_entry(scan, repo_dir, prefix, &rel, true, embedded);
    }
}

fn add_entry(
    scan: &mut GitFileScan<'_>,
    repo_dir: &Path,
    prefix: &str,
    rel: &Path,
    directory: bool,
    embedded: &mut Vec<String>,
) {
    match rel.to_str() {
        Some(name) if directory => embedded.push(name.to_owned()),
        Some(name) => {
            scan.paths.insert(normalize_path(&format!("{prefix}{name}")));
        }
        None => scan.unnamed.extend(git_unnamed_entry(repo_dir, prefix, rel, directory)),
    }
}
