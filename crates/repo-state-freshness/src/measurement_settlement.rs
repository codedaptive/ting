//! Remove a settled root without releasing its live worker's slot.

use std::sync::{Arc, PoisonError};

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::MeasurementRegistry;

pub(super) fn measurement_settlement(
    registry: &MeasurementRegistry,
    pending: &Arc<MeasurementPending>,
    answer: Answer,
) {
    let mut state = registry
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    state
        .pending
        .retain(|(_, other)| !Arc::ptr_eq(other, pending));
    pending.settle(answer);
}
