use std::sync::Arc;

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::RegistryState;

pub(super) fn settle_registered(
    state: &mut RegistryState,
    pending: &Arc<MeasurementPending>,
    answer: Answer,
) {
    state
        .pending
        .retain(|(_, other)| !Arc::ptr_eq(other, pending));
    pending.settle(answer);
}
