// codechi:test zit
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use super::builder_test_support::{default_key, idle_shared, idle_shared_with, indexed_repo};
use super::pre_install_buffer::PreInstallBuffer;
use super::pre_install_replay::PreInstallReplay;
use super::start_hold_watch::start_hold_watch;
use ::store::location::database_path;
use ::store::Store;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
use ::watch_sync::WatchSyncOptions;

#[test]
fn a_policy_that_turns_watching_off_starts_none_and_says_why() {
    let root = indexed_repo("start-hold-watch-off-repo");
    let (shared, recorded) = idle_shared_with("start-hold-watch-off", |options| {
        options.watch_options = Arc::new(|| {
            let env = HashMap::from([("CCTING_NO_WATCH".to_string(), "1".to_string())]);
            let probe = WatchProbe { env: Some(env), is_wsl: Some(false) };
            WatchSyncOptions { watch: WatchOptions { probe, ..WatchOptions::default() }, ..WatchSyncOptions::default() }
        });
    });
    let store = Arc::new(OnceLock::from(Arc::new(Store::open_writer(&database_path(&root)).unwrap())));
    let buffer = Arc::new(PreInstallBuffer::default());
    buffer.settle(PreInstallReplay::Nothing);
    let key = root.to_string_lossy().into_owned();
    assert!(start_hold_watch(&shared, &root, &default_key(&key), 1, &store, &buffer, (shared.options.watch_options)()).is_none());
    let logs = recorded.logs.all();
    assert!(logs.iter().any(|l| l.starts_with(&format!("File watcher disabled for {key} — "))), "{logs:?}");
}

mod integration {
    use super::*;

    #[test]
    fn rit_the_watcher_starts_on_the_root_with_the_services_options() {
        let root = indexed_repo("start-hold-watch-repo");
        let (shared, recorded) = idle_shared("start-hold-watch");
        let store = Arc::new(OnceLock::from(Arc::new(Store::open_writer(&database_path(&root)).unwrap())));
        let buffer = Arc::new(PreInstallBuffer::default());
        buffer.settle(PreInstallReplay::Nothing);
        let key = root.to_string_lossy().into_owned();
        let watch = start_hold_watch(&shared, &root, &default_key(&key), 1, &store, &buffer, (shared.options.watch_options)())
            .expect("watching");
        assert!(watch.is_active());
        assert!(recorded.logs.all().contains(&format!("File watcher active for {key} — graph will auto-sync on changes")));
    }
}
