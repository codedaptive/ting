// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::{idle_shared, repo};
use super::stop_watch::stop_watch;
use ::watch_sync::SyncRunner;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
use ::watch_sync::WatchSync;
use ::watch_sync::WatchSyncError;
use ::watch_sync::WatchSyncOptions;

fn started(root: &std::path::Path) -> WatchSync {
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watch = WatchOptions { debounce: Duration::from_millis(10), probe, ..WatchOptions::default() };
    let runner: SyncRunner = Box::new(|_, _| Err(WatchSyncError::Failed("not under test".into())));
    WatchSync::start(root, WatchSyncOptions { watch, ..WatchSyncOptions::default() }, runner).unwrap()
}

mod integration {
    use super::*;

    #[test]
    fn the_last_handle_is_stopped_and_another_handle_is_waited_out() {
        let root = repo("stop-watch-repo");
        let (shared, _) = idle_shared("stop-watch");
        let watch = Arc::new(started(&root));
        let other = watch.clone();
        let stopping = {
            let shared = shared.clone();
            std::thread::spawn(move || stop_watch(&shared, watch))
        };
        assert!(other.is_active());
        // It cannot stop while this handle is alive.
        assert!(!stopping.is_finished());
        drop(other);
        shared.notify();
        stopping.join().unwrap();
    }
}
