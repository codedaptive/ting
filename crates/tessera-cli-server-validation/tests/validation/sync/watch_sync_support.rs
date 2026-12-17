//! A `WatchSync` over a real watcher and a real store, for the edit-to-store measurement: the repository
//! cold-built into a store outside it, synced by the store-backed runner (`sync_with_store`), and each committed
//! sync's result delivered on a channel.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ::store_handle::Store;
use ::index_build::index_repo;
use ::watch_sync_store::sync_with_store;
use ::watcher_bursts::ChangeSet;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_sync::SyncResult;
use ::watcher_policy::WatchOptions;
use ::watcher_policy::WatchProbe;
use ::watch_sync_driver::WatchSync;
use ::watch_sync_hooks::WatchSyncOptions;

pub struct Live {
    /// Held so the watcher keeps running until the `Live` is dropped.
    _sync: WatchSync,
    /// Each committed sync's result, as `on_synced` reports it.
    pub synced: Receiver<SyncResult>,
    pub db: PathBuf,
}

/// Cold-builds `repo` into `db`, then watches it with `debounce` and the policy fixed to "on".
pub fn live(repo: &Path, db: &Path, debounce: Duration) -> Live {
    let store = Store::open_writer(db).unwrap();
    index_repo(repo, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    let root = repo.to_path_buf();
    let runner = Box::new(move |changes: &ChangeSet, scope: Option<&_>| {
        sync_with_store(&root, &store, changes, &IndexOptions::default(), scope, &mut NoSearchSink)
    });
    let (synced_tx, synced) = mpsc::channel();
    let synced_tx = Mutex::new(synced_tx);
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watch = WatchOptions { debounce, probe, ..WatchOptions::default() };
    let options = WatchSyncOptions {
        watch,
        on_synced: Some(Arc::new(move |result: &SyncResult| {
            let _ = synced_tx.lock().unwrap().send(result.clone());
        })),
        ..WatchSyncOptions::default()
    };
    let sync = WatchSync::start(repo, options, runner).unwrap();
    Live { _sync: sync, synced, db: db.to_path_buf() }
}

/// Whether the store holds a node named `name` in `path`.
pub fn has_node(store: &Store, path: &str, name: &str) -> bool {
    store.nodes_by_file(path).unwrap().iter().any(|node| node.name == name)
}
