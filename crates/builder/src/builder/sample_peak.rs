use std::sync::mpsc;
use std::time::Duration;

use super::BuilderMachine;

pub(super) fn sample_peak<R>(
    machine: &dyn BuilderMachine,
    every: Duration,
    run: impl FnOnce() -> R,
) -> (R, u64) {
    let mut highest = 0;
    let result = std::thread::scope(|scope| {
        let (stop, stopped) = mpsc::channel::<()>();
        let peak = &mut highest;
        scope.spawn(move || {
            while stopped.recv_timeout(every) == Err(mpsc::RecvTimeoutError::Timeout) {
                *peak = (*peak).max(machine.resident_memory());
            }
        });
        let result = run();
        drop(stop);
        result
    });
    (result, highest.max(machine.resident_memory()))
}
