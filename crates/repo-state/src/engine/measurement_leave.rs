use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use super::measurement_pending::MeasurementPending;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::settle_registered;

pub(super) struct MeasurementLeave<'a> {
    pub(super) registry: &'a MeasurementRegistry,
    pub(super) pending: Arc<MeasurementPending>,
}

impl Drop for MeasurementLeave<'_> {
    fn drop(&mut self) {
        let mut state = self
            .registry
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.pending.waiting.fetch_sub(1, Ordering::SeqCst) == 1 {
            settle_registered(&mut state, &self.pending, Ok(None));
        }
    }
}
