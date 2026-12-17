//! A watch-driven edit, add and delete compared row for row with a cold build of the final tree.
//! This test's sync uses `IndexOptions` with no scan config, as the builder's call to
//! `sync_project_with_store` does; that function loads the root's config itself. The watcher loads its own scope
//! config, and the fixture has no `ccting.json`, so both use defaults.

use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_sync::SyncResult;
use ::store_handle::Store;
use ::watch_sync_store::sync_with_store;
use ::watch_sync_driver::WatchSync;
use ::watch_sync_hooks::WatchSyncOptions;
use ::watcher_bursts::ChangeSet;
use ::watcher_policy::{WatchOptions, WatchProbe};
use crate::support::{git, snapshot, temp_tree, write};

#[test]
fn zit_watch_sync_after_edits_matches_a_cold_build() {
    let tree = temp_tree("watch-sync-after-edits");
    let root = tree.root.join("repo");
    write(&root, "src/greet.rs", "pub fn greet() { helper(); }\n");
    write(&root, "src/helper.rs", "pub fn helper() {}\n");
    write(&root, "Sources/App/Model.swift", "class Model { func load() {} }\n");
    write(&root, "Sources/App/Picker.swift", "class Picker {}\n");
    git(&root, &["init", "-q"]);

    let options = || IndexOptions {
        indexed_at: Some(1_000),
        threads: 2,
        ..IndexOptions::default()
    };
    let db = tree.root.join("index.db");
    let store = Store::open_writer(&db).unwrap();
    let initial = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None)
        .unwrap();
    assert!(initial.success, "{initial:?}");
    let runner_root = root.clone();
    let runner = Box::new(move |changes: &ChangeSet, scope: Option<&_>| {
        sync_with_store(&runner_root, &store, changes, &options(), scope, &mut NoSearchSink)
    });
    let (send, synced) = mpsc::channel();
    let send = Mutex::new(send);
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watch = WatchOptions {
        debounce: Duration::from_millis(50),
        probe,
        ..WatchOptions::default()
    };
    let watch_options = WatchSyncOptions {
        watch,
        on_synced: Some(Arc::new(move |result: &SyncResult| {
            let _ = send.lock().unwrap().send(result.clone());
        })),
        ..WatchSyncOptions::default()
    };
    let mut sync = WatchSync::start(&root, watch_options, runner).unwrap();

    writeln!(
        OpenOptions::new().append(true).open(root.join("Sources/App/Model.swift")).unwrap(),
        "\nfunc parityAddedSymbol() -> String {{ return \"parity-added-marker\" }}"
    )
    .unwrap();
    write(&root, "src/parity_probe.rs", "pub fn parity_probe_fn() -> u32 { 7 }\n");
    std::fs::remove_file(root.join("Sources/App/Picker.swift")).unwrap();
    sync.push_changes(ChangeSet {
        added: vec!["src/parity_probe.rs".into()],
        changed: vec!["Sources/App/Model.swift".into()],
        removed: vec!["Sources/App/Picker.swift".into()],
        full_rescan: false,
    });

    let expected: HashSet<String> = [
        "src/parity_probe.rs",
        "Sources/App/Model.swift",
        "Sources/App/Picker.swift",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let mut seen = HashSet::new();
    let deadline = Instant::now() + Duration::from_secs(600);
    while !expected.is_subset(&seen) {
        let result = synced
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("watch sync did not cover the edited paths before the hang guard");
        assert!(result.success, "{result:?}");
        seen.extend(result.added.into_iter().chain(result.modified).chain(result.removed));
    }
    sync.stop();
    let synced_store = Store::open_reader(&db).unwrap();
    let cold = Store::open_writer(&tree.root.join("cold.db")).unwrap();
    let result =
        index_repo(&root, &cold, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(snapshot(&synced_store), snapshot(&cold));
}
