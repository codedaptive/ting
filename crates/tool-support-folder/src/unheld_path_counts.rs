//! `unheld_path_counts`: how many of the repository's paths a sparse working copy does not hold, by class.
//! No sibling test: it needs a real repository. The tests `zit_unheld_*`
//! (crates/tessera/tests/tools/partial_folder.rs) prove it on git and jj working copies.

use std::collections::HashMap;
use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs, WorkTreeState};
use shared_git::default_vcs;
use shared::Language;
use source_api::SourceAccess;

use crate::{is_counted_source, jj_sparse_prefixes, paths_outside_prefixes, NotIndexedCounts};

/// The paths of the repository the working copy at `root` (the index root itself) does not hold, a sparse folder's
/// missing part (SPEC-ting-server rule 3), split as rule 46 splits them: a source file (`is_counted_source`, with the project's custom extensions from
/// `load_scan_config(root)`, read once per call, and `root` for path-based sources) is `code`,
/// another path whose file name has an extension is `data`, and a name with no extension or only a leading dot is
/// not counted. Only a folder with a git repository entry of its own (`Embedded` or `OtherWorkingCopy`) is counted,
/// because git walks up and a folder nested in another repository would otherwise be answered from the parent's
/// listing; a jj working copy with no git entry of its own counts none. A jj working copy
/// (`.jj/working_copy/tree_state` present) counts the paths of git's HEAD tree at `root` that its sparse prefixes leave
/// out (`paths_outside_prefixes`); no prefixes decoded counts none. Otherwise git's sparse checkout counts its tracked
/// paths left out of the working tree (`WorkTreeState::LeftOut`), from one whole-index listing (`Vcs::tracked_entries`)
/// because a count is needed and ccvcslib has no count of left-out paths (`Vcs::is_sparse` answers only whether any
/// is). Any error counts none.
pub fn unheld_path_counts(root: &Path, sources: &dyn SourceAccess) -> NotIndexedCounts {
    let vcs = default_vcs();
    if !matches!(vcs.own_repository(root), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)) {
        return NotIndexedCounts::default();
    }
    let overrides = sources.load_scan_config(root).overrides;
    let tree_state = root.join(".jj/working_copy/tree_state");
    if !tree_state.exists() {
        return vcs.tracked_entries(root).map_or(NotIndexedCounts::default(), |entries| {
            let left_out: Vec<String> = entries
                .iter()
                .filter(|entry| entry.state == WorkTreeState::LeftOut)
                .map(|entry| entry.path.to_string_lossy().into_owned())
                .collect();
            let (code, data) = split(left_out.iter().map(String::as_str), &overrides, root, sources);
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
            let (code, data) = split(entries.iter().map(|entry| entry.path.as_str()), &overrides, root, sources);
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
    sources: &dyn SourceAccess,
) -> (Vec<&'a str>, Vec<&'a str>) {
    let (code, other): (Vec<&str>, Vec<&str>) =
        paths.partition(|path| is_counted_source(path, Some(overrides), Some((sources, root))));
    let data = other
        .into_iter()
        .filter(|path| path.rsplit('/').next().and_then(|name| name.rfind('.')).is_some_and(|dot| dot > 0))
        .collect();
    (code, data)
}
