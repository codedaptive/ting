//! Bounded owner wait with coherent fanout to callers joining the same resolved root.

use std::path::Path;
use std::sync::mpsc::{RecvTimeoutError, SyncSender};
use std::time::{Duration, Instant};

use super::measurement_admission::{measurement_admission, Admission};
use super::measurement_budget_left::measurement_budget_left;
use super::measurement_pending::Answer;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::measurement_settlement;
use super::measurement_stop::MeasurementStop;

pub(super) fn bounded_measurement(
    registry: &'static MeasurementRegistry,
    root: &Path,
    database: &Path,
    timeout: Duration,
    clock: &(dyn Fn() -> Instant + Sync),
    work: impl FnOnce(&SyncSender<Answer>, &MeasurementStop) -> Answer + Send + 'static,
) -> Answer {
    let (pending, receive, start, wall) =
        match measurement_admission(registry, root, database, timeout, clock, work) {
            Admission::Unknown => return Ok(None),
            Admission::Joined(pending) => {
                let wall = Instant::now();
                let start = clock();
                return pending.answer_by(timeout, start, wall, clock);
            }
            Admission::Owner {
                pending,
                receive,
                start,
                wall,
            } => (pending, receive, start, wall),
        };
    let answer = loop {
        if pending.stop.requested() {
            break Ok(None);
        }
        let Some(left) = measurement_budget_left(timeout, start, wall, clock) else {
            break Ok(None);
        };
        match receive.recv_timeout(left.min(Duration::from_millis(10))) {
            Ok(Ok(None)) | Err(RecvTimeoutError::Timeout) => continue,
            Ok(answer) => {
                break if measurement_budget_left(timeout, start, wall, clock).is_none() {
                    Ok(None)
                } else {
                    answer
                };
            }
            Err(RecvTimeoutError::Disconnected) => break Ok(None),
        }
    };
    drop(receive);
    measurement_settlement(registry, &pending, answer);
    pending.answer()
}
