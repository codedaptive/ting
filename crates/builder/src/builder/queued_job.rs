use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::JobKind;

pub(super) fn queued_job(state: &ServiceState, key: &HoldKey) -> Option<String> {
    state
        .queue
        .find_queued(|job| job.root == key.root && job.folder == key.folder && job.kind == JobKind::ColdBuild)
        .map(|job| job.id.clone())
}
