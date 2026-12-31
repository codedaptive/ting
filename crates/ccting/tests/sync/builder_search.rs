// codechi:test rit
//! The builder service and the search sidecar, over JSON lines on a temp repository: a cold build leaves the sidecar
//! beside the index and a search read finds a node by name; a sync of an edit and a delete reaches it; a sidecar
//! that cannot be opened leaves the build and the sync done, with the warning logged; a sync whose delta passes the
//! writer's bound compacts the sidecar; a sidecar whose stamp fell behind the index (a sync with no sidecar) is
//! rebuilt on the hold's first sync. Searches read through tools' `SearchReader`, as the server does. Every wait is on
//! a message or a job line, never a sleep.

use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::json;
use ::store::location::database_path;
use ::store::location::search_index_file_path;
use ::store::Store;
use ::index::sync_repo;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::search::search::corpus::SearchReader;
use ::search::search::corpus::SearchWriter;

use crate::builder_service_support::{in_process_with, JobLines, Wire};
use crate::support::{temp_tree, write};
use crate::test_service_thread::TestServiceThread;

/// The ids the sidecar of `repo` matches for the one token `word`; `None` with no sidecar holding a corpus.
fn search_ids(repo: &Path, word: &str) -> Option<Vec<String>> {
    let mut reader = SearchReader::open(&database_path(repo)).unwrap()?;
    Some(reader.phrase_matches(&[word.to_string()], false).unwrap().ids)
}

fn node_id(repo: &Path, file: &str, name: &str) -> String {
    let store = Store::open_reader(&database_path(repo)).unwrap();
    store.nodes_by_file(file).unwrap().into_iter().find(|node| node.name == name).unwrap().id
}

/// A service in this process on `state`, with its diagnostics kept in the returned list.
fn service(state: &Path) -> (Wire, Arc<JobLines>, Arc<Mutex<Vec<String>>>, TestServiceThread) {
    let logs = Arc::new(Mutex::new(Vec::new()));
    let kept = logs.clone();
    let (wire, jobs, serving) = in_process_with(state, move |options| {
        options.log = Arc::new(move |line: &str| kept.lock().unwrap().push(line.to_string()));
    });
    (wire, jobs, logs, serving)
}

#[test]
fn rit_a_built_repository_is_searchable_and_a_sync_of_an_edit_and_a_delete_reaches_the_sidecar() {
    let tree = temp_tree("builder-search");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn apple() {}\n");
    write(&repo, "src/b.rs", "pub fn banana() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, jobs, logs, serving) = service(&tree.root.join("state"));

    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "building");
    assert!(jobs.wait_ended_ok("cold-build", &root), "the cold build ran: {:?}", jobs.all());
    let db = database_path(&repo);
    assert_eq!(search_index_file_path(&db).parent(), db.parent(), "beside the index");
    assert!(search_index_file_path(&db).is_file());
    assert_eq!(search_ids(&repo, "apple"), Some(vec![node_id(&repo, "src/a.rs", "apple")]));

    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    write(&repo, "src/a.rs", "pub fn apricot() {}\n");
    std::fs::remove_file(repo.join("src/b.rs")).unwrap();
    assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
    assert_eq!(search_ids(&repo, "apricot"), Some(vec![node_id(&repo, "src/a.rs", "apricot")]));
    assert_eq!(search_ids(&repo, "apple"), Some(vec![]), "the edit replaced the file's nodes");
    assert_eq!(search_ids(&repo, "banana"), Some(vec![]), "the deleted file's nodes are gone");
    assert!(logs.lock().unwrap().iter().all(|line| !line.contains("search sidecar")), "{:?}", logs.lock().unwrap());
    wire.close();
    serving.join().unwrap();
}

#[test]
fn rit_a_sidecar_that_cannot_be_opened_leaves_the_build_and_the_sync_done_with_the_warning_logged() {
    let tree = temp_tree("builder-search-blocked");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn apple() {}\n");
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_index_file_path(&database_path(&repo))).unwrap();
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, jobs, logs, serving) = service(&tree.root.join("state"));

    wire.request("ensure", json!({ "projectPath": root }));
    assert!(jobs.wait_ended_ok("cold-build", &root), "the build is done: {:?}", jobs.all());
    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    write(&repo, "src/b.rs", "pub fn banana() {}\n");
    let synced = wire.request("sync", json!({ "root": root }));
    assert_eq!(synced["ok"], true, "{synced}");
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    assert!(store.nodes_by_file("src/b.rs").unwrap().iter().any(|node| node.name == "banana"));
    let warned = format!("{root}: search sidecar:");
    let logs = logs.lock().unwrap().clone();
    assert!(logs.iter().filter(|line| line.starts_with(&warned)).count() >= 2, "the build's and the sync's: {logs:?}");
    wire.close();
    serving.join().unwrap();
}

/// Starts a service on `state`, opens `root` and waits for its cold build (when it has no index) and its catch-up.
fn held(state: &Path, root: &str) -> (Wire, Arc<Mutex<Vec<String>>>, TestServiceThread) {
    let (mut wire, jobs, logs, serving) = service(state);
    if wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"] == "building" {
        assert!(jobs.wait_ended_ok("cold-build", root), "the cold build ran: {:?}", jobs.all());
    }
    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    (wire, logs, serving)
}

/// Whether nothing logged so far is a search sidecar warning.
fn no_sidecar_warning(logs: &Mutex<Vec<String>>) -> bool {
    logs.lock().unwrap().iter().all(|line| !line.contains("search sidecar"))
}

#[test]
fn rit_a_sync_whose_delta_passes_the_writers_bound_compacts_the_sidecar() {
    let tree = temp_tree("builder-search-compact");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn apple() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, logs, serving) = held(&tree.root.join("state"), &root);
    // More functions than the writer's floor for a compaction (1000 rows outside the base), in one new file.
    let body: String = (0..1_001).map(|i| format!("pub fn many{i}() {{}}\n")).collect();
    write(&repo, "src/many.rs", &body);
    assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
    assert_eq!(search_ids(&repo, "apple"), Some(vec![node_id(&repo, "src/a.rs", "apple")]));
    assert!(no_sidecar_warning(&logs), "{:?}", logs.lock().unwrap());
    wire.close();
    serving.join().unwrap();
    // The service has let its writer go; the sidecar's delta is back within its bound, and it keeps the index's
    // revision: a sync it then misses is still caught by the next hold's startup check.
    assert!(!SearchWriter::open(&database_path(&repo)).unwrap().needs_compact().unwrap());
    synced_without_sidecar(&repo, "src/b.rs", "banana");
    let (mut wire, _, serving) = held(&tree.root.join("state-2"), &root);
    assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
    let banana = node_id(&repo, "src/b.rs", "banana");
    assert_eq!(search_ids(&repo, "banana"), Some(vec![banana]), "rebuilt from the index");
    wire.close();
    serving.join().unwrap();
}

/// Writes a file at `rel` in `repo` holding the one function `name` and syncs the index with no sidecar, moving it
/// past the sidecar's stamp.
fn synced_without_sidecar(repo: &Path, rel: &str, name: &str) {
    write(repo, rel, &format!("pub fn {name}() {{}}\n"));
    let store = Store::open_writer(&database_path(repo)).unwrap();
    let synced = sync_repo(repo, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert_eq!(synced.added, [rel]);
    store.close().unwrap();
    assert_eq!(search_ids(repo, name), Some(vec![]), "the sidecar missed the sync");
}

#[test]
fn rit_a_sidecar_whose_stamp_fell_behind_the_index_is_rebuilt_on_the_holds_first_sync() {
    let tree = temp_tree("builder-search-stale");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn apple() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, _, serving) = held(&tree.root.join("state"), &root);
    wire.close();
    serving.join().unwrap();
    synced_without_sidecar(&repo, "src/b.rs", "banana");

    let (mut wire, logs, serving) = held(&tree.root.join("state-2"), &root);
    assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
    let banana = node_id(&repo, "src/b.rs", "banana");
    assert_eq!(search_ids(&repo, "banana"), Some(vec![banana]), "rebuilt from the index");
    assert!(no_sidecar_warning(&logs), "{:?}", logs.lock().unwrap());
    wire.close();
    serving.join().unwrap();
}
