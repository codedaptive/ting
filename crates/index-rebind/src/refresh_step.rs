//! `refresh_step`: after a sync's sweep, rerun synthesis when the sync resolved.

use graph_data::GraphError;
use index_types::ResolutionOutcome;

/// The fork's synthesis refresh at the end of a sync (fork `4fdda779`, `src/index.ts`:1824-1834): `refresh`
/// (`refresh_synthesis`, which reruns synthesis only when the pending flag is `"1"`, then sets it to `"0"`) is
/// called once when the sync was not `cancelled` and its `resolution` `Ran`, and its error is returned. Otherwise
/// it returns without calling `refresh`.
///
/// Unlike the fork, which runs the refresh on the flag alone (`src/index.ts`:1825), here, as with `rebind_step` and
/// `sweep_step`, a sync that did not resolve (changed nothing, resolution off, cancelled or failed) leaves the flag
/// as it is, so the next sync that resolves runs it.
pub fn refresh_step(
    cancelled: bool,
    resolution: &ResolutionOutcome,
    refresh: impl FnOnce() -> Result<Option<usize>, GraphError>,
) -> Result<(), GraphError> {
    if cancelled || !matches!(resolution, ResolutionOutcome::Ran(_)) {
        return Ok(());
    }
    refresh()?;
    Ok(())
}
