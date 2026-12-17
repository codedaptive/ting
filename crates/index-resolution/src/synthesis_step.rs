//! `synthesis_step`: callback-edge synthesis after a cold build's resolution.

use index_types::{IndexResult, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};
use ::resolve_synthesis::synth_passes;
use graph_data::GraphError;

/// When `result.resolution` is `Ran`, calls `synthesize` once (the edges it wrote); when it succeeded, `settle` once
/// (clearing the store's synthesis-pending flag); then `edge_count` once (the store's edge count after it) whatever
/// `synthesize` returned. Otherwise calls none of the three, reports nothing and changes nothing. The count is read
/// after a failure too because synthesis writes in chunks and can fail after some have landed: the edges past the
/// resolution's `counts.edges` go into `edges_created` either way.
///
/// Progress: a `Linking` report with `current` 0 before `synthesize`, and, when it succeeded, one with `current`
/// equal to `total` right after it, before `settle`; a failed synthesis gets no second report. The fork reports
/// step 0 up front (`src/resolution/callback-synthesizer.ts`:5503-5518) and its last step only on completion
/// (`:5718`), and its caller swallows a throw (`src/resolution/index.ts`:3233-3244). `total` is the number of
/// ported synthesis passes (`synth_passes`). The fork adds 4 fixed steps (`callback-synthesizer.ts`:5458-5460),
/// goMethodContains, goImplements, dedupe-merge and insertMergedEdges, which Tessera does not count:
/// they run inside `synthesize` with no report of their own.
///
/// The fork synthesizes callback edges right after a cold build's resolution, best-effort, never failing the index
/// (`4fdda779`, `src/resolution/index.ts`:3225-3245, cold path `src/index.ts`:821-840). It records the written count
/// as `byMethod['callback-synthesis']` (store-ignored duplicates included) and reports `edgesCreated` as the
/// store's edge delta (`src/index.ts`:882-891). Where the fork drops a failure (its empty catch at
/// `index.ts`:3242-3244), this adds a warning to `result.warnings`, as it does for a failed edge count, and leaves
/// the resolution's variant and `success` as they were.
///
/// `settle` is Tessera's choice, not the fork's: the fork's `indexAll` leaves the flag alone and its migration seeds
/// it. A later sync's `refresh_synthesis` reruns synthesis only while the flag is `"1"`, so a cold build that
/// synthesized clears it; a failed synthesis leaves it as it was, so a sync can retry. A failed `settle` is a
/// warning and changes nothing else.
pub(crate) fn synthesis_step(
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    synthesize: impl FnOnce() -> Result<usize, GraphError>,
    settle: impl FnOnce() -> Result<(), GraphError>,
    edge_count: impl FnOnce() -> Result<usize, GraphError>,
) {
    let ResolutionOutcome::Ran(run) = &mut result.resolution else {
        return;
    };
    let total = synth_passes().len();
    progress(&IndexProgress { phase: IndexPhase::Linking, current: 0, total, current_file: None });
    match synthesize() {
        Ok(written) => {
            progress(&IndexProgress { phase: IndexPhase::Linking, current: total, total, current_file: None });
            run.stats.by_method.insert("callback-synthesis".to_string(), written);
            if let Err(e) = settle() {
                result.warnings.push(format!("callback synthesis pending flag failed: {e}"));
            }
        }
        Err(e) => result.warnings.push(format!("callback synthesis failed: {e}")),
    }
    match edge_count() {
        Ok(edges) => result.edges_created += edges.saturating_sub(run.counts.edges),
        Err(e) => result.warnings.push(format!("callback synthesis edge count failed: {e}")),
    }
}
