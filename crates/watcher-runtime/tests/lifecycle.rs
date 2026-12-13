use std::collections::HashMap;

use watcher_runtime::FileWatcher;
use watcher_policy::{WatchOptions, WatchProbe};
use watcher_events::WatchStartError;
use shared::test_support::TempDir;

fn no_watch() -> WatchOptions {
    let env = HashMap::from([("CCTING_NO_WATCH".to_string(), "1".to_string())]);
    WatchOptions { probe: WatchProbe { env: Some(env), is_wsl: Some(false) }, ..WatchOptions::default() }
}

#[test]
fn startup_distinguishes_disabled_watching_from_invalid_roots() {
    let root = &TempDir::new("start-disabled").path;
    let started = FileWatcher::start(root, no_watch(), |_| {});
    assert_eq!(started.err(), Some(WatchStartError::Disabled("CCTING_NO_WATCH=1 is set".into())));

    let base = &TempDir::new("start-missing").path;
    let root = base.join("gone");
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let started = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {});
    assert!(matches!(started, Err(WatchStartError::Failed(_))));
    std::fs::write(&root, "").unwrap();
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let file = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {});
    assert!(matches!(file, Err(WatchStartError::Failed(_))));
}

#[test]
fn dropping_an_active_watcher_releases_its_callback() {
    let root = &TempDir::new("start-real").path;
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let (tx, rx) = std::sync::mpsc::channel();
    let watcher = FileWatcher::start(root, WatchOptions { probe, ..WatchOptions::default() }, move |set| {
        tx.send(set).unwrap();
    }).unwrap();
    assert!(watcher.is_active());
    assert_eq!(watcher.degraded_reason(), None);
    drop(watcher);
    assert!(matches!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Disconnected)));
}
