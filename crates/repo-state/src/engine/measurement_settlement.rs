use std::sync::{Arc, PoisonError};

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::{MeasurementRegistry, RegistryState};

pub(super) fn measurement_settlement(
    registry: &MeasurementRegistry,
    pending: &Arc<MeasurementPending>,
    answer: Answer,
) {
    let mut state = registry
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    settle_registered(&mut state, pending, answer);
}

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
