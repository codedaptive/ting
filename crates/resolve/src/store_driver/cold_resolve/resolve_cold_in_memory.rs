use super::{
    resolve_cold_pooled::resolve_cold_pooled, resolve_cold_single::resolve_cold_single,
    ColdResolveFailed, ColdResolveOutput, ColdRun, ColdTally, SharedRustProject,
};
use crate::{driver::is_prerequisite, store_driver::parallel_chunks::resolve_chunk};
use ::resolve_base::context::ColdContext;
use ::shared::UnresolvedReference;
const MAX_WORKERS: usize = 16;
pub fn resolve_cold_in_memory(
    ctx: &ColdContext,
    initial_refs: &[UnresolvedReference],
    workers: usize,
    batch_size: usize,
    progress: &mut dyn FnMut(usize),
) -> Result<ColdResolveOutput, ColdResolveFailed> {
    if initial_refs.is_empty() {
        return Ok(ColdResolveOutput::default());
    }
    let workers = workers.clamp(1, MAX_WORKERS);
    let mut ordered = initial_refs.to_vec();
    ordered.sort_by_key(|r| r.row_id);
    let (prereqs, dependents) = ordered
        .into_iter()
        .partition(|r| is_prerequisite(&r.reference_kind));
    let run = ColdRun {
        ctx,
        project: SharedRustProject::build(ctx, workers)?,
        prereqs,
        dependents,
        batch_size: batch_size.max(1),
    };
    let mut tally = ColdTally::default();
    let mut last = 0;
    let mut report = |now| {
        if now > last {
            last = now;
            progress(now);
        }
    };
    if workers == 1 {
        resolve_cold_single(&run, &mut tally, &mut report);
    } else {
        resolve_cold_pooled(&run, workers, &mut tally, &mut report, &resolve_chunk)?;
    }
    report(initial_refs.len());
    Ok(tally.into_output())
}
