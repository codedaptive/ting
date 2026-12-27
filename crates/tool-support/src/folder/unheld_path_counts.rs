use std::collections::{HashMap, HashSet};
use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs};
use ::shared::git::default_vcs;
use ::shared::{FileSource, HeldPaths, Language, RevisionFileSource};
use ::source_files::{is_code_file, is_source_file_with, load_scan_config, DiskFileSource};

use super::{jj_sparse_prefixes, paths_outside_prefixes, prefixes_hold};
use crate::completeness::NotIndexedCounts;

pub fn unheld_path_counts(root: &Path) -> NotIndexedCounts {
    let vcs = default_vcs();
    if !matches!(vcs.own_repository(root), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)) {
        return NotIndexedCounts::default();
    }
    let overrides = load_scan_config(root).overrides;
    let tree_state = root.join(".jj/working_copy/tree_state");
    if !tree_state.exists() {
        let revision = vcs.revision(root).ok();
        let left_out = ::repo_state::left_out_paths(&vcs, root);
        let left_out_folders = left_out
            .iter()
            .flat_map(|path| path.match_indices('/').map(move |(end, _)| &path[..end]))
            .collect();
        let is_held = |rel: &str| git_holds(&vcs, root, &left_out, &left_out_folders, rel);
        let files = RevisionFileSource::new(
            &vcs,
            root,
            revision.as_ref(),
            Some(HeldPaths { source: &DiskFileSource, is_held: &is_held }),
        );
        let (code, data) = split(left_out.iter().map(String::as_str), &overrides, &files);
        return NotIndexedCounts { code: code.len(), data: data.len() };
    }
    let Some(prefixes) = std::fs::read(tree_state).ok().and_then(|bytes| jj_sparse_prefixes(&bytes)) else {
        return NotIndexedCounts::default();
    };
    if prefixes.is_empty() {
        return NotIndexedCounts::default();
    }
    let Ok(revision) = vcs.revision(root) else {
        return NotIndexedCounts::default();
    };
    let Ok(entries) = vcs.files_at_revision(root, &revision) else {
        return NotIndexedCounts::default();
    };
    let is_held = |rel: &str| prefixes_hold(&prefixes, rel);
    let files = RevisionFileSource::new(
        &vcs,
        root,
        Some(&revision),
        Some(HeldPaths { source: &DiskFileSource, is_held: &is_held }),
    );
    let (code, data) = split(
        paths_outside_prefixes(entries.iter().map(|entry| entry.path.as_str()), &prefixes).into_iter(),
        &overrides,
        &files,
    );
    NotIndexedCounts { code: code.len(), data: data.len() }
}

fn git_holds(
    vcs: &impl Vcs,
    root: &Path,
    left_out: &HashSet<String>,
    left_out_folders: &HashSet<&str>,
    rel: &str,
) -> bool {
    if rel.is_empty() {
        return true;
    }
    if left_out.contains(rel) {
        return false;
    }
    let asked = if left_out_folders.contains(rel) || DiskFileSource.is_dir(&root.join(rel)) {
        &format!("{rel}/")
    } else {
        rel
    };
    matches!(vcs.sparse_leaves_out(root, asked), Ok(false))
}

fn split<'a>(
    paths: impl Iterator<Item = &'a str>,
    overrides: &HashMap<String, Language>,
    files: &RevisionFileSource<'_, impl Vcs + Sync>,
) -> (Vec<&'a str>, Vec<&'a str>) {
    let (code, other): (Vec<&str>, Vec<&str>) = paths.partition(|path| {
        is_source_file_with(files, path, Some(overrides), Some(files.root)) || is_code_file(path)
    });
    let data = other
        .into_iter()
        .filter(|path| path.rsplit('/').next().and_then(|name| name.rfind('.')).is_some_and(|dot| dot > 0))
        .collect();
    (code, data)
}
