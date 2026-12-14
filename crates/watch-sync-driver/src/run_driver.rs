//! `run_driver`: the driver thread's loop.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::Instant;

use super::driver_message::DriverMessage;
use super::driver_shared::DriverShared;
use super::{SyncRunner, WatchSyncError};
use index_time::epoch_ms;
use watcher_runtime::FileWatcher;

/// Waits for a message or the retry deadline, whichever is first (never polls), then runs every sync that is due,
/// until a stop or every sender gone. Messages that arrived during a sync are taken in before the next one starts,
/// so a burst of change sets is synced together.
pub(super) fn run_driver(shared: Arc<DriverShared>, inbox: Receiver<DriverMessage>, mut runner: SyncRunner) {
    loop {
        let deadline = shared.state.lock().unwrap_or_else(|e| e.into_inner()).next_deadline();
        let message = match deadline {
            Some(at) => inbox.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match message {
            Ok(message) => {
                if !apply(&shared, message) {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !run_due(&shared, &inbox, &mut runner) {
            return;
        }
    }
}

/// Takes one message in; false for a stop.
fn apply(shared: &DriverShared, message: DriverMessage) -> bool {
    match message {
        DriverMessage::Changes(changes) => shared.state.lock().unwrap_or_else(|e| e.into_inner()).queue(&changes),
        DriverMessage::Wake => {}
        DriverMessage::Stop => return false,
    }
    true
}

/// Runs syncs while one is due, with the watcher's current scope; reports each outcome and degrades when `finish`
/// says so. False when a stop arrived.
fn run_due(shared: &DriverShared, inbox: &Receiver<DriverMessage>, runner: &mut SyncRunner) -> bool {
    loop {
        while let Ok(message) = inbox.try_recv() {
            if !apply(shared, message) {
                return false;
            }
        }
        let begun = shared.state.lock().unwrap_or_else(|e| e.into_inner()).begin(Instant::now(), epoch_ms(std::time::SystemTime::now()));
        let Some(changes) = begun else { return true };
        let scope = shared.watcher.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(FileWatcher::scope);
        let result = runner(&changes, scope.as_deref());
        match &result {
            Ok(synced) => shared.options.on_synced.iter().for_each(|f| f(synced)),
            Err(error @ (WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_))) => {
                shared.options.on_sync_error.iter().for_each(|f| f(error))
            }
            Err(WatchSyncError::LockUnavailable(_)) => {}
        }
        // The watcher is taken out under the state lock that records the degrade (the one place both are held,
        // always state first), so a re-arm, which sees the degrade only through that lock, never starts a watcher
        // this degrade then closes.
        let mut state = shared.state.lock().unwrap_or_else(|e| e.into_inner());
        let degraded = state.finish(result.as_ref().err(), Instant::now());
        let closed = degraded.as_ref().map(|_| shared.watcher.lock().unwrap_or_else(|e| e.into_inner()).take());
        drop(state);
        if let Some(reason) = degraded {
            degrade(shared, closed.flatten(), &reason);
        }
    }
}

/// The fork's `degrade` beyond the state: closes the `watcher` taken out for it (outside every lock, since stopping
/// it waits for its thread, which may be in `on_seen`), warns on stderr as the watcher's own degrade does, and calls
/// `on_degraded`. `finish` returns a reason once per degrade, so each degrade warns once.
fn degrade(shared: &DriverShared, watcher: Option<FileWatcher>, reason: &str) {
    drop(watcher);
    eprintln!("[Ting] File watcher disabled ({}): {reason}", shared.root.display());
    if let Some(on_degraded) = &shared.options.watch.on_degraded {
        on_degraded(reason);
    }
}
