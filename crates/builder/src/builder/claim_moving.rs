use ::index::overlay::{ClaimedBase, OverlayError};

pub(super) fn claim_moving(claim: Result<ClaimedBase, OverlayError>) -> bool {
    matches!(claim, Err(OverlayError::BaseMoving) | Ok(ClaimedBase { job_under_way: true, .. }))
}
