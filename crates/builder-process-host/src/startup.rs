use crate::pipes::ProcessEvent;
use builder_queue::BuilderQueueError;
use std::cell::Cell;
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// Calls `start` until it gives anything but `BuilderQueueError::Busy`, calling `wait(retry)` between tries, for at
/// most `busy_wait` of waits in all; then the last `Busy` is returned. Run once this process holds the state folder's
/// `builder.pid`, so cooperating builder processes cannot use its queue concurrently. A dead builder's lease can
/// remain busy until its heartbeat is older than `::builder_queue::BUILDER_LEASE_TTL`; a local open also causes Busy.
pub(crate) fn start_service<T>(
    mut start: impl FnMut() -> Result<T, BuilderQueueError>,
    mut wait: impl FnMut(Duration),
    busy_wait: Duration,
    retry: Duration,
) -> Result<T, BuilderQueueError> {
    let mut waited = Duration::ZERO;
    loop {
        match start() {
            Err(BuilderQueueError::Busy { .. }) if waited < busy_wait && !retry.is_zero() => {
                wait(retry);
                waited += retry;
            }
            other => return other,
        }
    }
}

/// One try of the start: the service, or a stop signal heard before or between tries.
enum Startup<T> {
    Started(T),
    Stopped,
}

/// Starts through `start_service` (waiting out a busy queue for at most `busy_wait`, trying every `retry`), but
/// a `Signalled` on `heard` before a try ends the wait: `Ok(None)`, and no later try. The queue-busy wait is a
/// Tessera-only step; the fork handles a signal during startup because its handlers are registered before it
/// starts (4fdda779 main.ts:165-175), and this gives that signal the same effect here.
pub(crate) fn start_until_stopped<T>(
    mut start: impl FnMut() -> Result<T, BuilderQueueError>,
    heard: &Receiver<ProcessEvent>,
    busy_wait: Duration,
    retry: Duration,
) -> Result<Option<T>, BuilderQueueError> {
    let stopping = Cell::new(false);
    let started = start_service(
        || {
            if stopping.get() || matches!(heard.try_recv(), Ok(ProcessEvent::Signalled)) {
                Ok(Startup::Stopped)
            } else {
                start().map(Startup::Started)
            }
        },
        |retry| stopping.set(matches!(heard.recv_timeout(retry), Ok(ProcessEvent::Signalled))),
        busy_wait,
        retry,
    )?;
    Ok(match started {
        Startup::Started(service) => Some(service),
        Startup::Stopped => None,
    })
}
