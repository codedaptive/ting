//! `owned_index_state`: the index-state and scope-digest pairs a whole-tree sync that owns its job finishes with.

use index_status::close_index_state;
use index_sync::SyncRun;
use index_git::SCOPE_DIGEST_KEY;
use graph_data::GraphError;
use graph_api::SyncReads;

/// The pairs a whole-tree sync that owns its job (`full`, `IndexOptions::job_step` off) adds to its finish, in this
/// order: the repair of a killed full index's `indexing` state (`close_index_state`), then the scope digest it read at
/// its start (`IndexOptions::scope_digest`, under `SCOPE_DIGEST_KEY`, server spec rule 11), or, when it read none (git
/// off), an empty digest in place of a non-empty stored one, so the next catch-up reads the scope as changed and
/// reconciles the whole tree once (an absent or empty one already reads as changed and is left alone). Any other sync
/// gets no pairs. The stored digest's read error is returned.
pub(super) fn owned_index_state(run: &SyncRun<'_, impl SyncReads>, full: bool) -> Result<Vec<(&'static str, String)>, GraphError> {
    let mut pairs = Vec::new();
    if !full || run.options.job_step {
        return Ok(pairs);
    }
    if let Some((key, value)) = close_index_state(run.store) {
        pairs.push((key, value.to_string()));
    }
    match &run.options.scope_digest {
        Some(digest) => pairs.push((SCOPE_DIGEST_KEY, digest.clone())),
        None if !run.store.metadata(SCOPE_DIGEST_KEY)?.unwrap_or_default().is_empty() => {
            pairs.push((SCOPE_DIGEST_KEY, String::new()));
        }
        None => {}
    }
    Ok(pairs)
}
