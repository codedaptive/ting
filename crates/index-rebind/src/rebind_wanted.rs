//! `rebind_wanted`: whether a sync's rebind runs after its resolution.

use index_types::ResolutionOutcome;

/// True when the sync was not `cancelled`, its first `resolution` `Ran`, and `delta` (`definition_delta`) names
/// something. A resolution that did not run or failed leaves references pending for a later run, which resolves
/// them against the graph as it is then; an empty delta means no definition set changed, so nothing can bind
/// differently.
pub(super) fn rebind_wanted(cancelled: bool, delta: &[String], resolution: &ResolutionOutcome) -> bool {
    !cancelled && !delta.is_empty() && matches!(resolution, ResolutionOutcome::Ran(_))
}
