use std::path::Path;

use super::marker_stamp::MarkerStamp;
use super::stamp_frameworks::stamp_frameworks;
use super::{stamp_index_build, stamp_index_state, stamp_module_config_snapshot, IndexResult};
use crate::{finish_git_index_state, GitIndexSnapshot, NOT_INDEXED_REMOVED_KEYS, SCOPE_DIGEST_KEY};
use ::repo_state::Vcs;
use ::shared::git::default_vcs;
use ::store::{Store, StoreBatch, StoreError};

#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_index_build(
    store: &Store,
    root: &Path,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    scope_digest: Option<&str>,
    scanned: &[String],
    frameworks: &[String],
    markers: &[(String, MarkerStamp)],
    recorded: bool,
    result: &IndexResult,
    not_indexed: &[(&str, String)],
    indexed_at: i64,
    job_step: bool,
    commit_tree: bool,
) -> Result<(), StoreError> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut push = |key: &str, value: &str| pairs.push((key.to_string(), value.to_string()));
    stamp_module_config_snapshot(store, root, &mut push);
    stamp_frameworks(&default_vcs(), store, root, commit_tree, scanned, frameworks, markers, recorded, &mut push);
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
    if job_step {
        return store.write_batch_with_metadata(&StoreBatch::default(), &metadata, indexed_at).map(|_| ());
    }
    let removed: &[&str] = if not_indexed.is_empty() { &[] } else { NOT_INDEXED_REMOVED_KEYS };
    store.finish_index_job_removing(&StoreBatch::default(), &metadata, removed, indexed_at).map(|_| ())
}
