//! Observe the shared registry and hold workers at native operation boundaries.

use super::changes_since_index::ACTIVE_MEASUREMENTS;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

pub use super::changes_since_index::changes_since_index_with_phases;
pub use super::measurement_phase::{MeasurementPhase, PhaseHook};
pub use super::measurement_stop::MeasurementStop;

pub fn unfinished() -> usize {
    ACTIVE_MEASUREMENTS
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .live
        .iter()
        .filter(|(_, handle)| handle.as_ref().is_none_or(|h| !h.is_finished()))
        .count()
}

pub fn waiters(root: &Path) -> usize {
    let root = super::measurement_root::measurement_root(root).unwrap();
    ACTIVE_MEASUREMENTS
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pending
        .iter()
        .find(|(key, _)| *key == root)
        .map_or(0, |(_, pending)| pending.waiters.load(Ordering::SeqCst))
}
