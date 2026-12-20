// codechi:test rit
use std::sync::PoisonError;

use super::measurement_registry::MeasurementRegistry;

impl MeasurementRegistry {
    pub(super) fn unfinished(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .live
            .iter()
            .filter(|(_, handle)| handle.as_ref().is_none_or(|h| !h.is_finished()))
            .count()
    }

    pub(super) fn is_idle(&self) -> bool {
        self.waiting_roots() == 0 && self.unfinished() == 0
    }

    fn waiting_roots(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pending
            .len()
    }
}
