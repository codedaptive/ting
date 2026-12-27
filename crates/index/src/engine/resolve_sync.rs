use super::{job_mark::JobMark, sync_run::SyncRun};
use crate::{resolve_scoped_step, IndexProgress, ResolutionOutcome, SyncResult};
use ::store::StoreError;

const NOTHING_CHANGED: &str =
    "nothing changed: no file was written or removed and no module config moved";

pub(super) fn resolve_sync(
    run: &SyncRun,
    mark: &mut JobMark<'_>,
    result: &mut SyncResult,
    changed: &[String],
    nothing_written: bool,
    configs_moved: bool,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<ResolutionOutcome, StoreError> {
    let configs_still = !result.cancelled && !configs_moved;
    if configs_still && nothing_written && result.removed.is_empty() {
        resolve_unchanged(run, mark, result, progress)
    } else {
        Ok(resolve_scoped_step(
            run.store,
            run.root,
            run.options,
            &mut result.extraction,
            progress,
            Some(changed),
            &|| run.cancelled(),
        ))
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
