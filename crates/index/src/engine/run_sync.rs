use std::collections::HashSet;

use super::edit_scope::EditScope;
use super::{
    definition_delta::definition_delta, definition_pairs::definition_pairs,
    delta_opens_synthesis::delta_opens_synthesis, finish_sync::finish_sync,
    follow_sync_frameworks::follow_sync_frameworks, is_overlay_layer::is_overlay_layer,
    job_mark::JobMark, module_config_step::module_config_step, new_sync_result::new_sync_result,
    open_sync_git_state::open_sync_git_state, open_synthesis::open_synthesis,
    rebind_step::rebind_step, reconcile::reconcile, reextract::reextract,
    refresh_stats::refresh_stats, refresh_step::refresh_step, remove_files::remove_files,
    resolve_sync::resolve_sync, sweep_step::sweep_step, sync_frameworks::SyncFrameworks,
    sync_frameworks_warnings::sync_frameworks_warnings,
    sync_run::SyncRun, sync_scope::SyncScope, sync_synthesis_due::sync_synthesis_due,
};
use crate::{
    elapsed_ms, fill_pending_search_counts, notify_search, pool_shape, rebuild_search, IndexPhase,
    IndexProgress, ResolutionOutcome, SyncResult,
};
use ::resolve::synthesis::{refresh_synthesis, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::search::SearchSink;
use ::store::StoreError;

fn record_stop(run: &SyncRun, result: &mut SyncResult) {
    if run.cancelled() || result.extraction.cancelled {
        result.mark_cancelled();
    }
}

pub(super) fn run_sync(
    run: &SyncRun,
    scope: SyncScope,
    mut mark: JobMark<'_>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    read_frameworks: impl FnOnce(&SyncRun, Option<Vec<String>>, &[String], bool) -> Result<SyncFrameworks, StoreError>,
) -> Result<SyncResult, StoreError> {
    progress(&IndexProgress {
        phase: IndexPhase::Scanning,
        current: 0,
        total: 0,
        current_file: None,
    });
    let mut pending = false;
    open_synthesis(
        &mut pending,
        || sync_synthesis_due(run.store),
        || {
            run.store
                .set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at)
        },
    )?;
    let git_state = open_sync_git_state(run, scope.full, mark.resumes())?;
    let (threads, window) = pool_shape(run.options);
    let files = run.options.files.unwrap_or(&::source_files::DiskFileSource);
    let plan = reconcile(files, run.root, &scope.candidates, threads, window);
    if !run.cancelled() {
        mark.mark(!plan.restat.is_empty())?;
        refresh_stats(run.store, &plan.restat, run.indexed_at)?;
    }
    let changed: Vec<String> = plan.added.iter().chain(&plan.modified).cloned().collect();
    let (mut result, removed) = new_sync_result(run, scope.files_checked, changed.len(), plan);
    let rewritten: HashSet<String> = changed.iter().chain(&removed).cloned().collect();
    let sampled: Vec<String> = rewritten.iter().cloned().collect();
    let before = definition_pairs(run.store, &sampled)?;
    let edits = EditScope::new(run.store, &rewritten)?;
    mark.mark(!removed.is_empty())?;
    remove_files(run, removed, &edits, &mut result, &mut pending)?;
    let frameworks = read_frameworks(run, scope.scanned, &result.added, !changed.is_empty())?;
    let (names, detected): (&[String], Option<&[String]>) = match &frameworks {
        SyncFrameworks::NotDetected => (&[], None),
        SyncFrameworks::Detected(names) => (names, Some(names)),
        SyncFrameworks::Recorded(names) => (names, None),
    };
    result.warnings.extend(sync_frameworks_warnings(&frameworks));
    let written = if run.cancelled() {
        Vec::new()
    } else {
        mark.mark(!changed.is_empty())?;
        reextract(
            run,
            &changed,
            &edits,
            &mut result,
            progress,
            names,
            &mut pending,
        )?
    };
    follow_sync_frameworks(run.store, detected, run.indexed_at);
    let delta = definition_delta(&before, &definition_pairs(run.store, &sampled)?);
    open_synthesis(
        &mut pending,
        || delta_opens_synthesis(run.store, &changed, &delta),
        || {
            run.store
                .set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at)
        },
    )?;
    record_stop(run, &mut result);
    let (configs_moved, config_snapshot) = if result.cancelled {
        (false, None)
    } else {
        module_config_step(run, &mut pending, &mut || mark.mark(true))?
    };
    result.extraction.resolution = resolve_sync(
        run,
        &mut mark,
        &mut result,
        &changed,
        written.is_empty(),
        configs_moved,
        progress,
    )?;
    record_stop(run, &mut result);
    let fresh: HashSet<String> = changed.into_iter().collect();
    rebind_step(run, &delta, &fresh, &result.extraction, &mut pending)?;
    sweep_step(run, &mut result.extraction, progress);
    record_stop(run, &mut result);
    refresh_step(result.cancelled, &result.extraction.resolution, || {
        if is_overlay_layer(run.store)? {
            return Ok(None);
        }
        refresh_synthesis(
            run.store,
            &StoreContext::new(run.store, run.root),
            run.indexed_at,
        )
    })?;
    result.success = !result.cancelled
        && !matches!(
            result.extraction.resolution,
            ResolutionOutcome::Failed { .. }
        );
    result.extraction.success = result.success;
    result.failed.sort();
    let git = git_state.as_ref().map(|(git, snapshot)| (*git, snapshot));
    let owed = git.is_some_and(|(_, snapshot)| snapshot.clear);
    let stamp_due = result.success && mark.is_set();
    result.warnings.extend(if mark.resumes() && result.success {
        if !is_overlay_layer(run.store)? {
            fill_pending_search_counts(run.store)?;
        }
        rebuild_search(run.store, search)
    } else {
        notify_search(run.store, search, &written, &result.removed, stamp_due)
    });
    finish_sync(
        run,
        scope.full,
        git,
        &result,
        mark.is_set(),
        owed,
        scope.not_indexed.as_ref(),
        config_snapshot.as_deref(),
    )?;
    result.extraction.timings.total_ms = elapsed_ms(run.started.elapsed());
    Ok(result)
}
