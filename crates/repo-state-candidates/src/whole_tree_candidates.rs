//! `whole_tree_candidates`: every path a whole-tree status scan classifies.

use std::path::Path;

use super::merge_candidates::merge_candidates;
use super::sync_candidate::SyncCandidate;
use source_api::SourceDiscovery;
use ::shared_model::ScanConfig;

/// The fork's full-scan candidates for the fallback of `getChangedFiles`: every file discovery lists under `root`
/// with `scan` (in scope), and every file of `tracked` (`(path, content_hash)` from the store) discovery no longer
/// lists (out of scope), sorted by path, each once. No stats are supplied and `never_parsed` is false: status
/// compares full content and never heals, retries grammar-load failures or refreshes records. The second value is how many files discovery listed (the fork's `filesChecked`).
pub fn whole_tree_candidates(
    sources: &dyn SourceDiscovery,
    root: &Path,
    tracked: Vec<(String, String)>,
    scan: &ScanConfig,
) -> (Vec<SyncCandidate>, usize) {
    let paths = sources.scan_directory(root, scan);
    let files_checked = paths.len();
    (merge_candidates(paths, tracked.into_iter().map(|(path, hash)| (path, hash, None, false)).collect()), files_checked)
}
