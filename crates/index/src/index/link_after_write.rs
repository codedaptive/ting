use std::path::Path;

use super::resolve_step::resolve_step;
use super::synthesis_step::synthesis_step;
use super::{IndexOptions, IndexProgress, IndexResult, ResolutionOutcome};
use ::resolve::synthesis::{synthesize_store, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub(super) type WriteFirst<'a> =
    dyn FnMut(&mut IndexResult, &mut dyn FnMut(&IndexProgress)) -> Result<(), StoreError> + 'a;

#[allow(clippy::too_many_arguments)]
pub(super) fn link_after_write(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    write: &mut WriteFirst<'_>,
) -> Result<(), StoreError> {
    let mut failed = None;
    result.resolution = if !result.cancelled && options.resolve {
        store
            .with_bulk_index_window(|store| match write(result, progress) {
                Ok(()) => Ok(resolve_step(store, root, options, result, progress, &|| false)),
                Err(err) => {
                    failed = Some(err);
                    Ok(ResolutionOutcome::NotRun { reason: "the write before resolution failed".into() })
                }
            })
            .unwrap_or_else(|e| ResolutionOutcome::Failed { error: e.to_string() })
    } else {
        write(result, progress)?;
        resolve_step(store, root, options, result, progress, &|| false)
    };
    if let Some(err) = failed {
        return Err(err);
    }
    synthesis_step(
        result,
        progress,
        || synthesize_store(store, &StoreContext::new(store, root)),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    let _ = (!fresh && result.success).then(|| store.prune_name_segment_vocab());
    Ok(())
}
