//! Test support for the watch-sync unit and integration tests: a state with a 100 ms debounce, change sets,
//! outcomes, a scripted runner, and a started `WatchSync` whose change sets a test hands to the driver itself (no OS
//! event timing).

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::driver_message::DriverMessage;
use super::watch_sync_state::WatchSyncState;
use super::{SyncRunner, WatchSync, WatchSyncError, WatchSyncOptions};
use ::index::new_index_result;
use ::watcher::ChangeSet;
use ::index::SyncResult;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;

/// The driver tests' debounce: the five backoffs before a degrade add up to 310 ms.
pub(super) const FAST: Duration = Duration::from_millis(10);
/// How long a driver test waits for an event before failing.
pub(super) const WAIT: Duration = Duration::from_secs(5);

/// A runner that reports each change set it is given on the returned channel and answers with `script` in order,
/// then with `then` for ever.
pub(super) fn scripted(
    script: Vec<Option<WatchSyncError>>,
    then: Option<WatchSyncError>,
) -> (SyncRunner, Receiver<ChangeSet>, Arc<Mutex<Option<WatchSyncError>>>) {
    let (calls, seen) = mpsc::channel();
    let mut script = VecDeque::from(script);
    let fallback = Arc::new(Mutex::new(then));
    let later = fallback.clone();
    let runner: SyncRunner = Box::new(move |changes, _| {
        let _ = calls.send(changes.clone());
        match script.pop_front().unwrap_or_else(|| later.lock().unwrap().clone()) {
            Some(error) => Err(error),
            None => Ok(synced()),
        }
    });
    (runner, seen, fallback)
}

/// Options with the watch policy fixed to "on" and the `FAST` debounce; degrades go to the returned channel.
pub(super) fn fast_options() -> (WatchSyncOptions, Receiver<String>) {
    let (send, degrades) = mpsc::channel();
    let send = Mutex::new(send);
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let on_degraded = Arc::new(move |reason: &str| {
        let _ = send.lock().unwrap().send(reason.to_string());
    });
    let watch = WatchOptions { debounce: FAST, probe, on_degraded: Some(on_degraded), ..WatchOptions::default() };
    (WatchSyncOptions { watch, ..WatchSyncOptions::default() }, degrades)
}

/// Hands `changes` to the driver as the watcher would.
pub(super) fn push(sync: &WatchSync, changes: ChangeSet) {
    sync.shared.messages.send(DriverMessage::Changes(changes)).unwrap();
}

/// A `WatchSync` on `root` with `fast_options` and `runner`.
pub(super) fn started(root: &Path, runner: SyncRunner) -> (WatchSync, Receiver<String>) {
    let (options, degrades) = fast_options();
    (WatchSync::start(root, options, runner).unwrap(), degrades)
}

pub(super) const DEBOUNCE: Duration = Duration::from_millis(100);

pub(super) fn state() -> WatchSyncState {
    WatchSyncState::new(DEBOUNCE)
}

/// A change set naming `paths` as changed.
pub(super) fn changed(paths: &[&str]) -> ChangeSet {
    ChangeSet { changed: paths.iter().map(|p| p.to_string()).collect(), ..ChangeSet::default() }
}

/// A change set asking for a rescan.
pub(super) fn rescan() -> ChangeSet {
    ChangeSet { full_rescan: true, ..ChangeSet::default() }
}

pub(super) fn locked() -> WatchSyncError {
    WatchSyncError::LockUnavailable("held".into())
}

pub(super) fn failed(message: &str) -> WatchSyncError {
    WatchSyncError::Failed(message.into())
}

pub(super) fn synced() -> SyncResult {
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: vec![],
        modified: vec![],
        removed: vec![],
        unchanged: 0,
        failed: vec![],
        not_read: vec![],
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(0, 0.0),
        warnings: vec![],
    }
}
