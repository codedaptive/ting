//! Cooperative cancellation at the boundaries of native measurement calls.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub(super) struct MeasurementStop(AtomicBool);

impl MeasurementStop {
    pub(super) fn requested(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(super) fn request(&self) {
        self.0.store(true, Ordering::Release);
    }
}
