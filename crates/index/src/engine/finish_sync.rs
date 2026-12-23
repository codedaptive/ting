use super::module_config_stamp_step::module_config_stamp_step;
use super::owned_index_state::owned_index_state;
use super::recorded_resolver_frameworks::recorded_resolver_frameworks;
use super::sync_run::SyncRun;
use crate::{finish_git_index_state, GitIndexSnapshot, SyncResult};
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, NOT_INDEXED_REMOVED_KEYS};
use ::repo_state::Vcs;
use ::resolve_base::module_config::{resolved_module_config_snapshot_with_base, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreBatch, StoreError};

#[allow(clippy::too_many_arguments)]
pub(super) fn finish_sync(
    run: &SyncRun,
    full: bool,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    result: &SyncResult,
    marked: bool,
    git_clear_owed: bool,
    not_indexed: Option<&[(&'static str, String); 3]>,
    config_snapshot: Option<&str>,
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
        config_snapshot,
        || run.store.metadata(MODULE_CONFIG_METADATA_KEY),
        |base| resolved_module_config_snapshot_with_base(&StoreContext::new(run.store, run.root), base),
        |now| stamped = Some(now.to_string()),
    );
    if let Some(now) = stamped {
        put(&mut pairs, MODULE_CONFIG_METADATA_KEY, now);
    }
    if let Some((key, value)) = recorded_resolver_frameworks(run.store, run.root) {
        put(&mut pairs, key, value);
    }
    write_finish(run, &pairs, removed, marked)
}

/// Writes `pairs` as the sync's finish: advisory for a job step, one `Store::finish_index_job_removing` that also
/// removes `removed` when `marked`, else one `Store::record_caught_up` of the pairs not stored yet, which also clears
/// the copied-in mark and removes nothing; with none differing it writes nothing unless the copied-in mark is set, when
/// it clears the mark alone.
fn write_finish(run: &SyncRun, pairs: &[(&str, String)], removed: &[&str], marked: bool) -> Result<(), StoreError> {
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
fn advisory(run: &SyncRun, pairs: &[(&str, String)]) {
    for (key, value) in pairs {
        let _ = run.store.set_metadata(key, value, run.indexed_at);
    }
}
