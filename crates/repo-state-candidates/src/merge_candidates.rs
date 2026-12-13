//! `merge_candidates`: merge discovered paths and tracked records into a reconcile's candidates.

use std::collections::BTreeMap;

use super::sync_candidate::SyncCandidate;
use ::source_files::SourceStat;

/// Every discovered path is in scope; tracked paths discovery omits are out of scope. Sort by path and keep each
/// path once. Tracked tuples carry `(path, hash, optional stat, never_parsed)`, including tracked-only paths.
/// Reconciliation supplies the record's stat and whether its errors include `parser_error` (a grammar-load failure).
/// A full-content status scan supplies no stats and `false` for `never_parsed`; untracked paths also carry `false`.
pub fn merge_candidates(
    paths: Vec<String>,
    tracked: Vec<(String, String, Option<SourceStat>, bool)>,
) -> Vec<SyncCandidate> {
    let mut tracked: BTreeMap<String, (String, Option<SourceStat>, bool)> = tracked
        .into_iter()
        .map(|(path, hash, stat, never_parsed)| (path, (hash, stat, never_parsed)))
        .collect();
    let mut candidates: Vec<SyncCandidate> = paths
        .into_iter()
        .map(|path| {
            let (tracked_hash, tracked_stat, never_parsed) = match tracked.remove(&path) {
                Some((hash, stat, never_parsed)) => (Some(hash), stat, never_parsed),
                None => (None, None, false),
            };
            SyncCandidate { path, tracked_hash, tracked_stat, never_parsed, in_scope: true }
        })
        .collect();
    candidates.extend(tracked.into_iter().map(|(path, (hash, stat, never_parsed))| SyncCandidate {
        path,
        tracked_hash: Some(hash),
        tracked_stat: stat,
        never_parsed,
        in_scope: false,
    }));
    candidates.sort_by(|a, b| a.path.cmp(&b.path));
    candidates.dedup_by(|a, b| a.path == b.path);
    candidates
}
