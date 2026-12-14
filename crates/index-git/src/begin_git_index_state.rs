//! `begin_git_index_state`: take, before any file is read, the git state a write starts from.

use std::collections::HashSet;
use std::path::Path;

use crate::git_changed_paths::git_changed_paths;
use crate::indexed_dirty_paths::indexed_dirty_paths;
use crate::git_index_snapshot::GitIndexSnapshot;
use crate::indexed_at_commit_key::INDEXED_AT_COMMIT_KEY;
use crate::indexed_dirty_paths_key::INDEXED_DIRTY_PATHS_KEY;
use graph_api::GraphError;
use ccvcslib::Vcs;

/// The fork's `beginGitIndexState`, run before a build (`full`, every file) or a sync (`full` for a whole-tree
/// reconcile, not for named paths) reads a file. Takes HEAD (`vcs.revision`, empty when it cannot answer), the
/// stored stamp and the trusted dirty set, and the paths `vcs` reports changed now. The stored set is not trusted when
/// the write `resumes` a job cut short: that job's rows may be past the stamp it left (server spec rule 56). A partial
/// write with a trusted stored set and an answer from `vcs` keeps the stamp and, first, stores the prior dirty set
/// plus the reported paths, so a crash cannot forget an uncommitted edit it was about to index; when that value is
/// already stored it writes nothing. Any other start writes nothing: the index is to claim no commit beyond what the
/// pairs `finish_git_index_state` returns say, so the snapshot's `clear` says the stored commit or dirty set must be
/// emptied in the write's finish, under those pairs, and is false when both are already empty. Until that finish
/// the stored commit stays, under the caller's incomplete mark once it writes a row (server spec rules 55 and 56).
/// `updated_at` stamps the metadata row (milliseconds since the epoch).
pub fn begin_git_index_state(
    store: &(impl graph_api::SyncReads + graph_api::MetadataWrites),
    vcs: &dyn Vcs,
    root: &Path,
    full: bool,
    resumes: bool,
    updated_at: i64,
) -> Result<GitIndexSnapshot, GraphError> {
    let head = vcs.revision(root).map(|revision| revision.0).unwrap_or_default();
    let stamp = store.metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let prior = if resumes { None } else { indexed_dirty_paths(store, &stamp)? };
    let dirty = git_changed_paths(vcs, root).map(|status| {
        let kept = if full { Vec::new() } else { prior.clone().unwrap_or_default() };
        let mut seen = HashSet::new();
        kept.into_iter().chain(status).filter(|p| seen.insert(p.clone())).collect::<Vec<_>>()
    });
    let held = store.metadata(INDEXED_DIRTY_PATHS_KEY)?.unwrap_or_default();
    let clear = match (&prior, &dirty) {
        (Some(_), Some(paths)) if !full => {
            let state = serde_json::json!({ "commit": stamp, "paths": paths }).to_string();
            if state != held {
                store.set_metadata(INDEXED_DIRTY_PATHS_KEY, &state, updated_at)?;
            }
            false
        }
        _ => !stamp.is_empty() || !held.is_empty(),
    };
    Ok(GitIndexSnapshot { head, stamp, dirty, clear })
}
