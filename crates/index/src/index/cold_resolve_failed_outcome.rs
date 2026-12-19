use super::ResolutionOutcome;
use ::resolve::store_driver::ColdResolveFailed;

pub(crate) fn cold_resolve_failed_outcome(failed: &ColdResolveFailed) -> ResolutionOutcome {
    ResolutionOutcome::Failed { error: failed.to_string() }
}
