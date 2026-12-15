//! The builder service and the search sidecar, over JSON lines on a temp repository: a cold build leaves the sidecar
//! beside the index and a search read finds a node by name; a sync of an edit and a delete reaches it; a sidecar
//! that cannot be opened leaves the build and the sync done, with the warning logged; a sync whose delta passes the
//! writer's bound compacts the sidecar; a sidecar whose stamp fell behind the index (a sync with no sidecar) is
//! rebuilt on the hold's first sync. Searches read through tools' `SearchReader`, as the server does. Every wait is on
//! a message or a job line, never a sleep.

use search_corpus_api::CorpusRead;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::json;
use ::store_location::database_path;
use ::store_handle::Store;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::search_sidecar::search_sidecar_path;
use ::search_reader::SearchReader;
use ::search_writer::SearchWriter;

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

mod sidecar;

pub(crate) fn cases(cases: &mut crate::Cases) {
    sidecar::cases(cases);
}
