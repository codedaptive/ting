//! `finish_index_build`: a successful cold build's closing metadata, written as the job's finish.

use std::path::Path;
use std::time::SystemTime;

use crate::stamp_frameworks::stamp_frameworks;
use crate::stamp_index_build::stamp_index_build;
use crate::stamp_index_state::stamp_index_state;
use crate::stamp_module_config_snapshot::stamp_module_config_snapshot;
use index_types::IndexResult;
use index_git::{finish_git_index_state, GitIndexSnapshot, SCOPE_DIGEST_KEY};
use crate::not_indexed_removed_keys::NOT_INDEXED_REMOVED_KEYS;
use ::repo_state::Vcs;
use ::store::{Store, StoreBatch, StoreError};

/// The end of a cold build that succeeded (server spec rules 52 and 56): collects, in this order, the module-config
/// snapshot (`stamp_module_config_snapshot`), the frameworks (`stamp_frameworks`, over `scanned`, `frameworks` and
/// `markers`), the git state as a full write when `git` is given (`finish_git_index_state`, no retries), the scope
/// digest under `SCOPE_DIGEST_KEY` when `scope_digest` is given (server spec rule 11), each `not_indexed` pair (the
/// walk's counts of code and data files passed over and of ignored paths, server spec rule 46), the build stamp
/// (`stamp_index_build`) and how the build ended (`stamp_index_state`), and writes them all in one
/// `Store::finish_index_job_removing` with no rows, stamped `indexed_at`; when `not_indexed` is not empty the same
/// call removes `NOT_INDEXED_REMOVED_KEYS`, the retired ignored-path count. That one transaction raises the write
/// count and clears the incomplete mark, so it runs after the search sidecar's stamp, as the build's last store
/// write; it writes no content rows, so `Store::content_revision`, which the stamp holds, does not move. Its error
/// is returned, and then none of the pairs is written and nothing is removed.
#[allow(clippy::too_many_arguments)] // the store, root and result, the three detection inputs, the git state, the
// scope digest and the not-indexed counts.
pub fn finish_index_build(
    store: &Store,
    root: &Path,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    scope_digest: Option<&str>,
    scanned: &[String],
    frameworks: &[String],
    markers: &[(String, Option<(SystemTime, u64)>)],
    result: &IndexResult,
    not_indexed: &[(&str, String)],
    indexed_at: i64,
) -> Result<(), StoreError> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut push = |key: &str, value: &str| pairs.push((key.to_string(), value.to_string()));
    stamp_module_config_snapshot(store, root, &mut push);
    stamp_frameworks(store, root, scanned, frameworks, markers, &mut push);
    if let Some((vcs, snapshot)) = git {
        for (key, value) in finish_git_index_state(vcs, root, snapshot, true, &[]) {
            push(key, &value);
        }
    }
    if let Some(digest) = scope_digest {
        push(SCOPE_DIGEST_KEY, digest);
    }
    for (key, value) in not_indexed {
        push(key, value);
    }
    stamp_index_build(result, &mut push);
    stamp_index_state(result, &mut push);
    let metadata: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect();
    let removed: &[&str] = if not_indexed.is_empty() { &[] } else { NOT_INDEXED_REMOVED_KEYS };
    store.finish_index_job_removing(&StoreBatch::default(), &metadata, removed, indexed_at).map(|_| ())
}
