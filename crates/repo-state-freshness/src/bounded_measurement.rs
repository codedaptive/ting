//! Bounded owner wait with coherent fanout to callers joining the same resolved root.

use std::path::Path;
use std::sync::mpsc::{RecvTimeoutError, SyncSender};
use std::time::{Duration, Instant};

use super::measurement_admission::{measurement_admission, Admission};
use super::measurement_pending::Answer;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::measurement_settlement;
use super::measurement_stop::MeasurementStop;

/// Admission samples the borrowed clock on every non-join, non-ending path after resolving the root; an owner
/// samples it again while waiting. Joiners do not sample their clocks and inherit the owner's deadline.
/// `Ok(None)` on the zero-capacity channel is progress, not a final unknown answer. Dropping the receiver
/// unblocks delivery on timeout or shutdown; the live slot remains held until actual thread exit.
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
            Admission::Joined(pending) => return pending.answer(),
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
        let elapsed = clock().saturating_duration_since(start).max(wall.elapsed());
        let Some(left) = timeout.checked_sub(elapsed).filter(|left| !left.is_zero()) else {
            break Ok(None);
        };
        // Shutdown must wake the owner even while its worker is inside a native call and cannot send progress.
        // This short receive slice observes the stop flag without borrowing the caller's clock into a worker.
        match receive.recv_timeout(left.min(Duration::from_millis(10))) {
            Ok(Ok(None)) | Err(RecvTimeoutError::Timeout) => continue,
            Ok(answer) => {
                let elapsed = clock().saturating_duration_since(start).max(wall.elapsed());
                break if elapsed >= timeout { Ok(None) } else { answer };
            }
            Err(RecvTimeoutError::Disconnected) => break Ok(None),
        }
    };
    drop(receive);
    measurement_settlement(registry, &pending, answer);
    pending.answer()
}
