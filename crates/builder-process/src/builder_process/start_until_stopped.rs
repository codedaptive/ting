//! `start_until_stopped`: the builder service's start, ended early by a stop signal.

use std::cell::Cell;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use super::process_event::ProcessEvent;
use super::start_service::start_service;
use ::builder::BuilderQueueError;

/// One try of the start: the service, or a stop signal heard before or between tries.
enum Startup<T> {
    Started(T),
    Stopped,
}

/// Starts through `start_service` (waiting out a busy queue for at most `busy_wait`, trying every `retry`), but
/// a `Signalled` on `heard` before a try ends the wait: `Ok(None)`, and no later try. The queue-busy wait is a
/// Ting-only step; the fork handles a signal during startup because its handlers are registered before it
/// starts (4fdda779 main.ts:165-175), and this gives that signal the same effect here.
pub(super) fn start_until_stopped<T>(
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
