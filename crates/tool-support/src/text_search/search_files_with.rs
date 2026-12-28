use super::{line_hits, line_regex, searchable_paths, text_bytes, CappedHits, GrepError, GrepOptions};
use crate::folder::{sparse_hold_of, sparse_top_of, SparseHold, SparseTop};
use ::ccvcslib::Vcs;
use ::graph::disk::path_within_root_in;
use ::shared::FileSource;
use std::path::Path;

pub(super) fn search_files_with(
    vcs: &impl Vcs,
    source: &dyn FileSource,
    root: &Path,
    files: &[String],
    pattern: &str,
    opts: &GrepOptions,
    capped: &mut CappedHits,
) -> Result<usize, GrepError> {
    let top = sparse_top_of(vcs, root);
    if top == SparseTop::Unknown {
        return Ok(files.len());
    }
    let known: Vec<_> = files
        .iter()
        .filter(|path| sparse_hold_of(vcs, &top, path) != SparseHold::Unknown)
        .cloned()
        .collect();
    let searchable = searchable_paths(source, root, &known);
    let mut unreadable = files.len() - known.len() + searchable.skipped;
    if searchable.paths.is_empty() {
        return Ok(unreadable);
    }
    let regex = line_regex(pattern, opts.fixed, opts.ignore_case)?;
    for path in &searchable.paths {
        let raw = path_within_root_in(source, root, path)
            .and_then(|absolute| source.read_file(&absolute, u64::MAX).ok()?.bytes);
        match raw {
            Some(raw) => line_hits(path, &text_bytes(&raw), &regex, |hit| capped.add(hit)),
            None => unreadable += 1,
        }
    }
    Ok(unreadable)
}
