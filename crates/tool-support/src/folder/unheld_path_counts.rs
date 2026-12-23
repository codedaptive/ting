use std::collections::HashMap;
use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs};
use ::shared::git::default_vcs;
use ::shared::Language;
use ::source_files::{is_code_file, is_source_file_with, load_scan_config};

use super::{jj_sparse_prefixes, paths_outside_prefixes, RevisionFileSource};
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
        let files = RevisionFileSource { vcs: &vcs, root, revision: revision.as_ref() };
        let left_out = ::repo_state::left_out_paths(&vcs, root);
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
    let files = RevisionFileSource { vcs: &vcs, root, revision: Some(&revision) };
    let (code, data) = split(entries.iter().map(|entry| entry.path.as_str()), &overrides, &files);
    NotIndexedCounts {
        code: paths_outside_prefixes(code, &prefixes),
        data: paths_outside_prefixes(data, &prefixes),
    }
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
