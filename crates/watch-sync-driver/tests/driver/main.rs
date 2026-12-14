//! Drive the real sync thread with channel-controlled runners and the existing test-support feature.
mod lifecycle;
mod recovery;
mod delivery;

use shared::test_support::TempDir;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use watch_sync_driver::{SyncRunner, WatchSync};
use watch_sync_errors::WatchSyncError;
use watch_sync_hooks::WatchSyncOptions;
use watcher_bursts::ChangeSet;
use index_data::SyncResult;
use resolve_store_results::StoreResolution;
use watcher_policy::WatchOptions;
use watcher_policy::WatchProbe;

/// The driver tests' debounce: the five backoffs before a degrade add up to 310 ms.
const FAST: Duration = Duration::from_millis(10);
/// How long a driver test waits for an event before failing.
const WAIT: Duration = Duration::from_secs(5);

/// A runner that reports each change set it is given on the returned channel and answers with `script` in order,
/// then with `then` for ever.
fn scripted(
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
fn fast_options() -> (WatchSyncOptions, Receiver<String>) {
    let (send, degrades) = mpsc::channel();
    let send = Mutex::new(send);
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let on_degraded = Arc::new(move |reason: &str| {
        let _ = send.lock().unwrap().send(reason.to_string());
    });
    let watch = WatchOptions { debounce: FAST, probe, on_degraded: Some(on_degraded), ..WatchOptions::default() };
    (WatchSyncOptions { watch, ..WatchSyncOptions::default() }, degrades)
}

/// A `WatchSync` on `root` with `fast_options` and `runner`.
fn started(root: &Path, runner: SyncRunner) -> (WatchSync, Receiver<String>) {
    let (options, degrades) = fast_options();
    (WatchSync::start(root, options, runner).unwrap(), degrades)
}

/// A change set naming `paths` as changed.
fn changed(paths: &[&str]) -> ChangeSet {
    ChangeSet { changed: paths.iter().map(|p| p.to_string()).collect(), ..ChangeSet::default() }
}

/// A change set asking for a rescan.
fn rescan() -> ChangeSet {
    ChangeSet { full_rescan: true, ..ChangeSet::default() }
}

fn locked() -> WatchSyncError {
    WatchSyncError::LockUnavailable("held".into())
}

/// A committed sync that did nothing.
fn synced() -> SyncResult<StoreResolution> {
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: vec![],
        modified: vec![],
        removed: vec![],
        unchanged: 0,
        failed: vec![],
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: index_data::IndexResult::new(0, 0.0),
        warnings: vec![],
    }
}
