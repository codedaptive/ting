// codechi:test zit

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::index::overlay::sync_base;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::shared::{FileRecord, Language};
use ::store::Store;
use ::watch_sync::{sync_with_store, WatchSync, WatchSyncOptions};
use ::watcher::{ChangeSet, WatchOptions, WatchProbe};

use crate::support::{git, options, temp_tree, write, TempTree};

const PYTHON: &str = "#!/usr/bin/env python3\ndef tool_main():\n    pass\n";
const PLAIN: &str = "plain text\n";

fn fixture(name: &str, gained: bool) -> (TempTree, Store) {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    write(&root, "keep.rs", "pub fn keep() {}\n");
    write(&root, "bin/tool", if gained { PLAIN } else { PYTHON });
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let result = index_repo(&root, &store, &options(&GitVcs::default()), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.file_by_path("bin/tool").unwrap().is_some(), !gained);
    assert_eq!(!store.nodes_by_name("tool_main").unwrap().is_empty(), !gained);
    (tree, store)
}

fn paths(store: &Store) -> Vec<String> {
    let mut paths: Vec<_> = store.all_files().unwrap().into_iter().map(|file| file.path).collect();
    paths.sort();
    paths
}

fn compare_with_cold(root: &Path, cold_path: &Path, store: &Store, gained: bool) {
    let cold = Store::open_writer(cold_path).unwrap();
    let result = index_repo(root, &cold, &options(&GitVcs::default()), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let expected = if gained { vec!["bin/tool", "keep.rs"] } else { vec!["keep.rs"] };
    assert_eq!(paths(&cold), expected, "cold build paths");
    assert_eq!(paths(store), paths(&cold), "updated index paths");
    for index in [&cold, store] {
        assert_eq!(index.file_by_path("bin/tool").unwrap().map(|file| file.language), gained.then_some(Language::Python));
        assert_eq!(!index.nodes_by_name("tool_main").unwrap().is_empty(), gained, "Python symbol in script");
    }
}

fn catch_up(gained: bool) {
    let (tree, store) = fixture("shebang-catch-up", gained);
    let root = tree.root.join("repo");
    write(&root, "bin/tool", if gained { PYTHON } else { PLAIN });
    let vcs = GitVcs::default();
    let result = sync_base(&root, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    compare_with_cold(&root, &tree.root.join("cold.db"), &store, gained);
}

fn watch(gained: bool) {
    let (tree, store) = fixture("shebang-watcher", gained);
    let root = tree.root.join("repo");
    let db = tree.root.join("index.db");
    let runner_root = root.clone();
    let runner = Box::new(move |changes: &ChangeSet, scope: Option<&_>| {
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, ..IndexOptions::default() };
        sync_with_store(&runner_root, &store, changes, &options, scope, &mut NoSearchSink)
    });
    let watch = WatchOptions {
        debounce: Duration::from_millis(50),
        probe: WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) },
        ..WatchOptions::default()
    };
    let records = Store::open_reader(&db).unwrap();
    let indexed_record: Option<Arc<dyn Fn(&str) -> Option<FileRecord> + Send + Sync>> =
        Some(Arc::new(move |rel: &str| records.file_by_path(rel).ok().flatten()));
    let options = WatchSyncOptions { watch, indexed_record, ..WatchSyncOptions::default() };
    let mut sync = WatchSync::start(&root, options, runner).unwrap();
    let reader = Store::open_reader(&db).unwrap();
    write(&root, "bin/tool", if gained { PYTHON } else { PLAIN });
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let present = reader.file_by_path("bin/tool").unwrap().is_some();
        let symbol = !reader.nodes_by_name("tool_main").unwrap().is_empty();
        if present == gained && symbol == gained {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    sync.stop();
    compare_with_cold(&root, &tree.root.join("cold.db"), &reader, gained);
}

#[test]
fn zit_a_shebang_gained_is_added_by_catch_up() {
    catch_up(true);
}

#[test]
fn zit_a_shebang_lost_is_removed_by_catch_up() {
    catch_up(false);
}

#[test]
fn zit_a_shebang_gained_is_added_by_watcher() {
    watch(true);
}

#[test]
fn zit_a_shebang_lost_is_removed_by_watcher() {
    watch(false);
}
