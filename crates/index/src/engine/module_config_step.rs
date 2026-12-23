use std::collections::HashSet;

use super::config_before_context::ConfigBeforeContext;
use super::open_synthesis::open_synthesis;
use super::plan_rebind::plan_rebind;
use super::sync_run::SyncRun;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::repo_state::Revision;
use ::resolve::rust::rust_files_reached_by_manifests;
use ::resolve_base::module_config::{
    changed_module_configs, module_config_languages, module_config_snapshot, parse_module_config_snapshot,
    MODULE_CONFIG_METADATA_KEY,
};
use ::resolve_base::store_context::StoreContext;
use ::shared::Language;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::{ResolutionEdge, StoreError};

const REQUEUE_FILES_PER_STEP: usize = 256;

pub(super) fn module_config_step(
    run: &SyncRun,
    pending: &mut bool,
    before_write: &mut dyn FnMut() -> Result<(), StoreError>,
) -> Result<(bool, Option<String>), StoreError> {
    if !run.options.resolve {
        return Ok((false, None));
    }
    let stored = run.store.metadata(MODULE_CONFIG_METADATA_KEY)?;
    let after = StoreContext::new(run.store, run.root);
    let now = module_config_snapshot(&after, stored.as_deref());
    let changed = changed_module_configs(stored.as_deref(), &now);
    if !changed.is_empty() {
        if run.cancelled() {
            return Ok((true, None));
        }
        open_synthesis(pending, || Ok(true), || run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at))?;
        before_write()?;
        for language in module_config_languages(&changed) {
            if run.cancelled() {
                return Ok((true, None));
            }
            let files = if language == Language::Rust {
                Some(reached_rust_files(run, &changed, stored.as_deref(), &after)?)
            } else {
                None
            };
            if requeue(run, language, files.as_deref())? {
                return Ok((true, None));
            }
        }
        run.store.set_metadata(MODULE_CONFIG_METADATA_KEY, &now, run.indexed_at)?;
    }
    Ok((!changed.is_empty(), Some(now)))
}

fn reached_rust_files(
    run: &SyncRun,
    changed: &[String],
    stored: Option<&str>,
    after: &StoreContext,
) -> Result<Vec<String>, StoreError> {
    let before = ConfigBeforeContext::new(
        after,
        run.options.git,
        run.root,
        Revision(run.store.metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default()),
        changed,
    );
    let mut files = run.store.file_paths()?;
    files.retain(|path| path.ends_with(".rs"));
    let reached = rust_files_reached_by_manifests(
        changed,
        &parse_module_config_snapshot(stored),
        &before,
        after,
        &files,
    );
    if before.listing_failed() {
        return Ok(files);
    }
    Ok(reached.into_iter().collect())
}

fn requeue(run: &SyncRun, language: Language, files: Option<&[String]>) -> Result<bool, StoreError> {
    let Some(files) = files else {
        if rebind(run, run.store.resolution_edges_by_source_language(language)?)? {
            return Ok(true);
        }
        return Ok(run.store.requeue_parked_references_by_language_with_stop(language, None, run.cancel)?.stopped);
    };
    if files.is_empty() {
        return Ok(run.cancelled());
    }
    for step in files.chunks(REQUEUE_FILES_PER_STEP) {
        if rebind(run, run.store.resolution_edges_by_source_files(step)?)? {
            return Ok(true);
        }
        if run.store.requeue_parked_references_in_files(step, run.cancel)?.stopped {
            return Ok(true);
        }
    }
    Ok(false)
}

fn rebind(run: &SyncRun, edges: Vec<ResolutionEdge>) -> Result<bool, StoreError> {
    let (ids, references) = plan_rebind(edges, &HashSet::new());
    if !references.is_empty()
        && run.store.replace_edges_with_references_with_stop(&ids, &references, run.cancel)?.stopped
    {
        return Ok(true);
    }
    Ok(run.cancelled())
}
