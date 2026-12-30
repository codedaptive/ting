use std::collections::{BTreeSet, HashSet};
use ::store::layer_file::OverrideCause;

use super::config_before_context::ConfigBeforeContext;
use super::open_synthesis::open_synthesis;
use super::plan_rebind::plan_rebind;
use super::sync_run::SyncRun;
use crate::INDEXED_AT_COMMIT_KEY;
use ::repo_state::Revision;
use ::resolve::rust::rust_files_reached_by_manifests;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::{
    changed_module_configs, module_config_languages, module_config_snapshot,
    parse_module_config_snapshot, MODULE_CONFIG_METADATA_KEY,
};
use ::resolve_base::store_context::StoreContext;
use ::shared::Language;
use ::store::StoreError;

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
        open_synthesis(
            pending,
            || Ok(true),
            || {
                run.store
                    .set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at)
            },
        )?;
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
            let reach = changed.iter()
                .filter(|path| module_config_languages(std::slice::from_ref(*path)).contains(&language))
                .cloned()
                .map(OverrideCause::ModuleConfigurationFile)
                .collect();
            if requeue(run, language, files.as_deref(), &reach)? {
                return Ok((true, None));
            }
        }
    }
    Ok((!changed.is_empty(), Some(now)))
}

fn reached_rust_files(
    run: &SyncRun,
    changed: &[String],
    stored: Option<&str>,
    after: &StoreContext,
) -> Result<Vec<String>, StoreError> {
    let stamp = run.store.metadata(INDEXED_AT_COMMIT_KEY)?;
    let before = ConfigBeforeContext::new(
        after,
        run.options.git,
        run.root,
        Revision(stamp.unwrap_or_default()),
        changed,
    );
    let mut files = run.store.file_paths()?;
    files.retain(|path| path.ends_with(".rs"));
    let recorded = parse_module_config_snapshot(stored);
    let reached = rust_files_reached_by_manifests(changed, &recorded, &before, after, &files);
    if before.listing_failed() {
        return Ok(files);
    }
    Ok(reached.into_iter().collect())
}

fn requeue(
    run: &SyncRun,
    language: Language,
    files: Option<&[String]>,
    reach: &BTreeSet<OverrideCause>,
) -> Result<bool, StoreError> {
    let edges = match files {
        Some([]) => return Ok(run.cancelled()),
        Some(files) => run.store.resolution_edges_by_source_files(files)?,
        None => run.store.resolution_edges_by_source_language(language)?,
    };
    let (ids, references) = plan_rebind(edges, &HashSet::new());
    let causes = if run.store.is_layered() {
        ids.iter().map(|&id| (id, reach.clone())).collect()
    } else {
        ::store::HideCauses::new()
    };
    if !references.is_empty()
        && run
            .store
            .replace_edges_with_references_with_stop(&ids, &references, &causes, run.cancel)?
            .stopped
    {
        return Ok(true);
    }
    if run.cancelled() {
        return Ok(true);
    }
    let requeued = match files {
        Some(files) => run
            .store
            .requeue_parked_references_in_files(files, reach, run.cancel)?,
        None => run
            .store
            .requeue_parked_references_by_language_with_stop(language, None, reach, run.cancel)?,
    };
    Ok(requeued.stopped)
}
