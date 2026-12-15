//! `scope_changes`: the paths of an overlay's folder whose scope differs from its merged view.

use std::collections::BTreeSet;
use std::path::Path;

use source_api::SourceDiscovery;
use ::shared_model::ScanConfig;
use ::source_data::ScanSkipStats;
use store_handle::Store;
use store_kit::StoreError;

/// The paths whose scope at `folder` differs from what `handle` (the overlay write handle, whose `all_files` is the
/// stack's merged view) holds, sorted ascending without repeats (spec rule 11: an overlay holds the paths whose scope
/// differs from the base). The folder is walked under `scan` with the discovery a whole-tree sync uses
/// (`scan_directory_with_options`), whose not-indexed tallies it adds to `stats` for the caller's closing write
/// (spec rule 46). A walked path the merged view lacks was brought into scope; a merged path the walk did not
/// find, that the working copy holds (`holds`), was put out of scope, and the sync of it drops it from the view. A
/// merged path the working copy does not hold is left out: a sparse folder's absent path is answered by the base
/// (spec rule 3).
///
/// It is not a whole-tree sync of the handle because that would tombstone every base path a sparse folder does not
/// check out, and rewrite the stat row of every base file whose mtime differs in this folder.
pub(super) fn scope_changes(
    handle: &Store,
    folder: &Path,
    scan: &ScanConfig,
    holds: &dyn Fn(&str) -> bool,
    stats: &mut ScanSkipStats,
) -> Result<Vec<String>, StoreError> {
    let walked: BTreeSet<String> = source_files::DiskSource.scan_directory_with_options(folder, scan, None, Some(stats)).into_iter().collect();
    let merged: BTreeSet<String> = handle.all_files()?.into_iter().map(|file| file.path).collect();
    let brought_in = walked.difference(&merged);
    let put_out = merged.difference(&walked).filter(|path| holds(path));
    Ok(brought_in.chain(put_out).cloned().collect::<BTreeSet<String>>().into_iter().collect())
}
