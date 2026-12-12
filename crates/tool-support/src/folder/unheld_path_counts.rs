use std::collections::HashMap;
use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs, WorkTreeState};
use ::shared::git::default_vcs;
use ::shared::Language;
use ::source_files::{is_counted_source, load_scan_config};

use super::{jj_sparse_prefixes, paths_outside_prefixes};
use crate::completeness::NotIndexedCounts;

pub fn unheld_path_counts(root: &Path) -> NotIndexedCounts {
    let vcs = default_vcs();
    if !matches!(vcs.own_repository(root), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)) {
        return NotIndexedCounts::default();
    }
    let overrides = load_scan_config(root).overrides;
    let tree_state = root.join(".jj/working_copy/tree_state");
    if !tree_state.exists() {
        return vcs.tracked_entries(root).map_or(NotIndexedCounts::default(), |entries| {
            let left_out: Vec<String> = entries
                .iter()
                .filter(|entry| entry.state == WorkTreeState::LeftOut)
                .map(|entry| entry.path.to_string_lossy().into_owned())
                .collect();
            let (code, data) = split(left_out.iter().map(String::as_str), &overrides, root);
            NotIndexedCounts { code: code.len(), data: data.len() }
        });
    }
    let Some(prefixes) = std::fs::read(tree_state).ok().and_then(|bytes| jj_sparse_prefixes(&bytes)) else {
        return NotIndexedCounts::default();
    };
    if prefixes.is_empty() {
        return NotIndexedCounts::default();
    }
    vcs.revision(root).and_then(|revision| vcs.files_at_revision(root, &revision)).map_or(
        NotIndexedCounts::default(),
        |entries| {
            let (code, data) = split(entries.iter().map(|entry| entry.path.as_str()), &overrides, root);
            NotIndexedCounts {
                code: paths_outside_prefixes(code, &prefixes),
                data: paths_outside_prefixes(data, &prefixes),
            }
        },
    )
}

/// `paths` split into source files and the other paths whose file name has an extension (a dot past its first
/// character); the rest are dropped.
fn split<'a>(
    paths: impl Iterator<Item = &'a str>,
    overrides: &HashMap<String, Language>,
    root: &Path,
) -> (Vec<&'a str>, Vec<&'a str>) {
    let (code, other): (Vec<&str>, Vec<&str>) =
        paths.partition(|path| is_counted_source(path, Some(overrides), Some(root)));
    let data = other
        .into_iter()
        .filter(|path| path.rsplit('/').next().and_then(|name| name.rfind('.')).is_some_and(|dot| dot > 0))
        .collect();
    (code, data)
}
