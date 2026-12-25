use std::collections::HashSet;

use super::edit_scope::EditScope;
use super::{
    definition_delta::definition_delta, definition_pairs::definition_pairs,
    delta_opens_synthesis::delta_opens_synthesis, finish_sync::finish_sync,
    follow_sync_frameworks::follow_sync_frameworks, is_overlay_layer::is_overlay_layer,
    job_mark::JobMark, module_config_step::module_config_step, open_synthesis::open_synthesis,
    rebind_step::rebind_step, reconcile::reconcile, reextract::reextract,
    refresh_stats::refresh_stats, refresh_step::refresh_step, remove_files::remove_files,
    sweep_step::sweep_step, sync_framework_names::sync_framework_names, sync_run::SyncRun,
    sync_scope::SyncScope, sync_synthesis_due::sync_synthesis_due,
};
use crate::{
    begin_git_index_state, elapsed_ms, fill_pending_search_counts, new_index_result, notify_search,
    pool_shape, rebuild_search, resolve_scoped_step, IndexPhase, IndexProgress, ResolutionOutcome,
    SyncResult,
};
use ::resolve::synthesis::{refresh_synthesis, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::search::SearchSink;
use ::store::StoreError;

const NOTHING_CHANGED: &str =
    "nothing changed: no file was written or removed and no module config moved";

fn record_stop(run: &SyncRun, result: &mut SyncResult) {
    if run.cancelled() || result.extraction.cancelled {
        result.mark_cancelled();
    }
}

fn resolve_unchanged(
    run: &SyncRun,
    mark: &mut JobMark<'_>,
    result: &mut SyncResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<ResolutionOutcome, StoreError> {
    if run.options.resolve && run.store.pending_references_count()? > 0 {
        mark.mark(true)?;
        return Ok(resolve_scoped_step(
            run.store,
            run.root,
            run.options,
            &mut result.extraction,
            progress,
            None,
            &|| run.cancelled(),
        ));
    }
    Ok(ResolutionOutcome::NotRun {
        reason: NOTHING_CHANGED.into(),
    })
}

pub(super) fn run_sync(
    run: &SyncRun,
    scope: SyncScope,
    mut mark: JobMark<'_>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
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
    let git_state = match run.options.git {
        Some(git) => Some((
            git,
            begin_git_index_state(
                run.store,
                git,
                run.root,
                scope.full,
                mark.resumes(),
                run.indexed_at,
            )?,
        )),
        None => None,
    };
    let (threads, window) = pool_shape(run.options);
    let plan = reconcile(run.root, &scope.candidates, threads, window);
    if !run.cancelled() {
        mark.mark(!plan.restat.is_empty())?;
        refresh_stats(run.store, &plan.restat, run.indexed_at)?;
    }
    let changed: Vec<String> = plan.added.iter().chain(&plan.modified).cloned().collect();
    let mut result = SyncResult {
        success: false,
        cancelled: false,
        files_checked: scope.files_checked,
        added: plan.added,
        modified: plan.modified,
        removed: Vec::new(),
        unchanged: plan.unchanged,
        failed: plan
            .unreadable
            .iter()
            .map(|(path, _)| path.clone())
            .collect(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(changed.len(), elapsed_ms(run.started.elapsed())),
        warnings: plan
            .unreadable
            .iter()
            .map(|(path, err)| format!("could not read {path}: {err}"))
            .collect(),
    };
    let rewritten: HashSet<String> = changed.iter().chain(&plan.removed).cloned().collect();
    let sampled: Vec<String> = rewritten.iter().cloned().collect();
    let before = definition_pairs(run.store, &sampled)?;
    let edits = EditScope::new(run.store, &rewritten)?;
    mark.mark(!plan.removed.is_empty())?;
    remove_files(run, plan.removed, &edits, &mut result, &mut pending)?;
    let frameworks = sync_framework_names(run, scope.scanned, &result.added, !changed.is_empty())?;
    let written = if run.cancelled() {
        Vec::new()
    } else {
        mark.mark(!changed.is_empty())?;
        let names = frameworks.as_deref().unwrap_or_default();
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
    follow_sync_frameworks(run.store, frameworks.as_deref(), run.indexed_at);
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
    let configs_still = !result.cancelled && !configs_moved;
    result.extraction.resolution =
        if configs_still && written.is_empty() && result.removed.is_empty() {
            resolve_unchanged(run, &mut mark, &mut result, progress)?
        } else {
            resolve_scoped_step(
                run.store,
                run.root,
                run.options,
                &mut result.extraction,
                progress,
                Some(&changed),
                &|| run.cancelled(),
            )
        };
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
