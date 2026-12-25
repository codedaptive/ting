use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use super::measurement_budget_left::measurement_budget_left;
use super::measurement_leave::MeasurementLeave;
use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::measurement_settlement;

pub(super) fn measurement_wait(
    waiter: MeasurementLeave<'_>,
    timeout: Duration,
    start: Instant,
    wall: Instant,
    clock: &(dyn Fn() -> Instant + Sync),
) -> Answer {
    let mut first_look = true;
    loop {
        let left = measurement_budget_left(timeout, start, wall, clock);
        let stopped = waiter.pending.stop.requested();
        if first_look || left.is_some() {
            if let Some(answer) = waiter.pending.settled_answer() {
                return answer;
            }
        }
        first_look = false;
        let Some(left) = left.filter(|_| !stopped) else {
            return Ok(None);
        };
        let slice = left.min(Duration::from_millis(10));
        if !take_turn(waiter.registry, &waiter.pending, slice) {
            return Ok(None);
        }
    }
}

fn take_turn(
    registry: &MeasurementRegistry,
    pending: &Arc<MeasurementPending>,
    slice: Duration,
) -> bool {
    let received = match pending.receive.try_lock() {
        Ok(slot) => receive_slice(slot, slice),
        Err(TryLockError::Poisoned(poisoned)) => receive_slice(poisoned.into_inner(), slice),
        Err(TryLockError::WouldBlock) => {
            pending.wait_slice(slice);
            return true;
        }
    };
    match received {
        None => pending.stop.requested(),
        Some(Ok(Ok(None)) | Err(RecvTimeoutError::Timeout)) => true,
        Some(Ok(answer)) => {
            measurement_settlement(registry, pending, answer);
            true
        }
        Some(Err(RecvTimeoutError::Disconnected)) => {
            measurement_settlement(registry, pending, Ok(None));
            true
        }
    }
}

fn receive_slice(
    slot: MutexGuard<'_, Option<Receiver<Answer>>>,
    slice: Duration,
) -> Option<Result<Answer, RecvTimeoutError>> {
    slot.as_ref().map(|receive| receive.recv_timeout(slice))
}
