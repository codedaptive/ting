//! `finish_sync`: a successful sync's closing metadata, written as the job's finish when the sync set its mark.

use crate::module_config_stamp_step::module_config_stamp_step;
use crate::owned_index_state::owned_index_state;
use index_sync::SyncRun;
use index_git::{finish_git_index_state, GitIndexSnapshot};
use index_sync::SyncResult;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use index_git::INDEXED_DIRTY_PATHS_KEY;
use index_stamps::NOT_INDEXED_REMOVED_KEYS;
use ccvcslib::Vcs;
use ::resolve_base_snapshot::{resolved_module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base_store::StoreContext;
use store_handle::Store;
use graph_data::StoreBatch;
use store_kit::StoreError;

/// The end of a sync (server spec rules 52 and 56). A sync that did not succeed (cancelled, or resolution failed)
/// finishes nothing: an incomplete mark it set stays. A successful sync collects, in this order: on a whole-tree sync
/// that owns its job, the index-state and scope-digest pairs of `owned_index_state`; on a sync that owns its job, the
/// three not-indexed counts of its whole-tree walk when given (`not_indexed`, server spec rule 46; a named sync
/// passes none and leaves the stored ones); with `git`, the git state (a full write when `full`, with `result.failed`
/// as retries); and with resolution on, the module-config snapshot, with the files resolution read
/// (`module_config_stamp_step`). That is the sync's only write of the snapshot, after the sweep, so a sync stopped
/// before its finish leaves the stored one in place and the next sync sees the same change. A step of its caller's
/// job never closes the index state: its caller's job is not finished yet, and a job cut short is never shown as
/// finished, so the caller's finish closes it and records the scope digest and the counts with it (`fold_stamp`, on a
/// fold that reconciled the whole tree).
///
/// A sync that owns its job and set the mark (`marked`, `JobMark`) writes them all in one
/// `Store::finish_index_job_removing` with no rows, stamped `run.indexed_at`, which raises the write count, clears the
/// incomplete mark and moves `Store::revision`; its error is returned. When it writes the counts, the same call
/// removes `NOT_INDEXED_REMOVED_KEYS`, the retired ignored-path count. A sync that is one step of its caller's job
/// (`IndexOptions::job_step`) writes each pair with `Store::set_metadata`, advisory, its errors dropped: its caller's
/// job finishes. An owned sync that set no mark wrote no row on a complete index (server spec rules 52 and 56): it
/// writes only the pairs whose stored value differs, in one write that sets no mark, leaves the count and clears the
/// copied-in mark (`Store::record_caught_up`, rule 55), its error returned; that write cannot remove a key, so the
/// retired count stays until a marked finish removes it. With none differing it writes nothing and the revision
/// stays, unless the copied-in mark is set, when it clears the mark alone and the revision moves. An overlay write
/// handle whose pin no longer matches (`StoreError::StaleLayer` from `Store::copied_in`) reads as not marked, since a
/// seed marks only a plain store; any other error from that read is returned. When the git start owes
/// a clear of the stored commit and dirty set (`git_clear_owed`, `GitIndexSnapshot::clear`), the emptied commit and
/// dirty set come first and a pair the finish collected for the same key replaces them, so a whole-tree sync records
/// HEAD and a named one leaves the commit empty: until this write the index keeps the commit and dirty set its last
/// finished job recorded, under the incomplete mark when the sync set one (server spec rules 55 and 56). It writes
/// metadata only, so `Store::content_revision`, the search sidecar's stamp, stays where the sync's row writes left it.
pub(super) fn finish_sync(
    run: &SyncRun<'_, store_handle::Store>,
    full: bool,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    result: &SyncResult,
    marked: bool,
    git_clear_owed: bool,
    not_indexed: Option<&[(&'static str, String); 3]>,
) -> Result<(), StoreError> {
    if !result.success {
        return Ok(());
    }
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if git_clear_owed {
        pairs.extend([(INDEXED_AT_COMMIT_KEY, String::new()), (INDEXED_DIRTY_PATHS_KEY, String::new())]);
    }
    for (key, value) in owned_index_state(run, full)? {
        put(&mut pairs, key, value);
    }
    let counts = not_indexed.filter(|_| !run.options.job_step);
    for (key, value) in counts.into_iter().flatten() {
        put(&mut pairs, key, value.clone());
    }
    let removed: &[&str] = if counts.is_some() { NOT_INDEXED_REMOVED_KEYS } else { &[] };
    if let Some((vcs, snapshot)) = git {
        for (key, value) in finish_git_index_state(vcs, run.root, snapshot, full, &result.failed) {
            put(&mut pairs, key, value);
        }
    }
    let mut stamped = None;
    module_config_stamp_step(
        run.options.resolve,
        || run.store.metadata(MODULE_CONFIG_METADATA_KEY),
        |prev| resolved_module_config_snapshot(&StoreContext::new(run.store, run.root), prev),
        |now| stamped = Some(now.to_string()),
    );
    if let Some(now) = stamped {
        put(&mut pairs, MODULE_CONFIG_METADATA_KEY, now);
    }
    write_finish(run, &pairs, removed, marked)
}

/// Writes `pairs` as the sync's finish: advisory for a job step, one `Store::finish_index_job_removing` that also
/// removes `removed` when `marked`, else one `Store::record_caught_up` of the pairs not stored yet, which also clears
/// the copied-in mark and removes nothing; with none differing it writes nothing unless the copied-in mark is set, when
/// it clears the mark alone.
fn write_finish(run: &SyncRun<'_, store_handle::Store>, pairs: &[(&str, String)], removed: &[&str], marked: bool) -> Result<(), StoreError> {
    if run.options.job_step {
        advisory(run, pairs);
        return Ok(());
    }
    if marked {
        let metadata: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (*key, value.as_str())).collect();
        run.store.finish_index_job_removing(&StoreBatch::default(), &metadata, removed, run.indexed_at)?;
        return Ok(());
    }
    let changed = unstored(run.store, pairs)?;
    if changed.is_empty() && !copied_in(run.store)? {
        return Ok(());
    }
    run.store.record_caught_up(&changed, run.indexed_at)
}

/// Whether `store`'s own copied-in mark is set. An overlay write handle whose pin no longer matches
/// (`StoreError::StaleLayer`) reads as not marked: a seed marks only a plain store, never an overlay.
fn copied_in(store: &Store) -> Result<bool, StoreError> {
    match store.copied_in() {
        Err(StoreError::StaleLayer { .. }) => Ok(false),
        read => read,
    }
}

/// The pairs whose stored value is not the one in the pair; an absent key differs from every value, "" included.
fn unstored<'p>(store: &Store, pairs: &'p [(&str, String)]) -> Result<Vec<(&'p str, &'p str)>, StoreError> {
    let mut changed = Vec::new();
    for (key, value) in pairs {
        if store.metadata(key)?.as_deref() != Some(value.as_str()) {
            changed.push((*key, value.as_str()));
        }
    }
    Ok(changed)
}

/// Sets `key` to `value` in `pairs`: a later value for a key replaces the earlier one in its place.
fn put<'k>(pairs: &mut Vec<(&'k str, String)>, key: &'k str, value: String) {
    match pairs.iter_mut().find(|(held, _)| *held == key) {
        Some(pair) => pair.1 = value,
        None => pairs.push((key, value)),
    }
}

/// Writes each pair with `Store::set_metadata`, which moves no revision; a write error is dropped.
fn advisory(run: &SyncRun<'_, store_handle::Store>, pairs: &[(&str, String)]) {
    for (key, value) in pairs {
        let _ = run.store.set_metadata(key, value, run.indexed_at);
    }
}
