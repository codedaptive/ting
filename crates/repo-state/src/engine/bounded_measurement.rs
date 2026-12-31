use std::path::Path;
use std::sync::mpsc::SyncSender;
use std::time::{Duration, Instant};

use super::measurement_admission::{measurement_admission, Admission};
use super::measurement_pending::Answer;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_stop::MeasurementStop;
use super::measurement_wait::measurement_wait;

pub(super) fn bounded_measurement(
    registry: &'static MeasurementRegistry,
    root: &Path,
    database: &Path,
    timeout: Duration,
    clock: &(dyn Fn() -> Instant + Sync),
    work: impl FnOnce(&SyncSender<Answer>, &MeasurementStop) -> Answer + Send + 'static,
) -> Answer {
    match measurement_admission(registry, root, database, timeout, clock, work) {
        Admission::Unknown => Ok(None),
        Admission::Admitted {
            waiter,
            start,
            wall,
        } => measurement_wait(waiter, timeout, start, wall, clock),
    }
}
