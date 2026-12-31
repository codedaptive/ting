use super::{
    is_canonical_indexed_path, line_hits, line_regex, searchable_paths, text_bytes, CappedHits,
    GrepError, GrepOptions,
};
use crate::folder::{read_view, sparse_read_of, SparseRead, SparseTop};
use ::ccvcslib::Vcs;
use ::graph::disk::path_within_root_in;
use ::shared::FileSource;
use std::path::Path;

pub(super) fn search_files_with(
    vcs: &(impl Vcs + Sync),
    source: &dyn FileSource,
    root: &Path,
    layered: bool,
    top: &SparseTop,
    files: &[String],
    pattern: &str,
    opts: &GrepOptions,
    capped: &mut CappedHits,
) -> Result<usize, GrepError> {
    if matches!(top, SparseTop::Unknown) {
        return Ok(files.len());
    }
    let (known, not_held): (Vec<_>, Vec<_>) = files
        .iter()
        .cloned()
        .partition(|path| sparse_read_of(vcs, top, path, layered) == SparseRead::Disk);
    let searchable = searchable_paths(source, root, &known);
    let use_view = layered && !not_held.is_empty();
    if searchable.paths.is_empty() && !use_view {
        return Ok(files.len());
    }
    let regex = line_regex(pattern, opts.fixed, opts.ignore_case)?;
    let unreadable = searchable.skipped
        + search_paths(&searchable.paths, &regex, capped, |path| {
            let absolute = path_within_root_in(source, root, path)?;
            source.read_file(&absolute, u64::MAX).ok()?.bytes
        });
    if !use_view {
        return Ok(unreadable + not_held.len());
    }
    let missed = read_view(vcs, root, source, top, |view, folder| {
        search_paths(&not_held, &regex, capped, |path| {
            if !is_canonical_indexed_path(path) {
                return None;
            }
            view.read_file(&folder.join(path), u64::MAX).ok()?.bytes
        })
    })
    .unwrap_or(not_held.len());
    Ok(unreadable + missed)
}

fn search_paths(
    paths: &[String],
    regex: &regex::bytes::Regex,
    capped: &mut CappedHits,
    read: impl Fn(&str) -> Option<Vec<u8>>,
) -> usize {
    let mut unreadable = 0;
    for path in paths {
        match read(path) {
            Some(raw) => line_hits(path, &text_bytes(&raw), regex, |hit| capped.add(hit)),
            None => unreadable += 1,
        }
    }
    unreadable
}
