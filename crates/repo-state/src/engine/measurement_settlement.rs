use std::sync::{Arc, PoisonError};

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::MeasurementRegistry;
use super::settle_registered::settle_registered;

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
