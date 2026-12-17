//! Store-backed coverage of the index and sync status writers.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index_build::index_repo;
use ::index_status::{read_index_status_facts, IndexState, FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use ::index_engine::{sync_paths, sync_repo};
use ::index_types::IndexOptions;
use index_data::IndexPhase;
use ::index_search::NoSearchSink;
use ::store_handle::Store;
use ::watcher_bursts::ChangeSet;

use crate::support::{temp_tree, write};

const FILE: &str = "Sources/App/main.swift";

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

fn row(db: &Path, key: &str) -> Option<(String, i64)> {
    let connection = rusqlite::Connection::open(db).unwrap();
    let mut statement = connection.prepare("SELECT value, updated_at FROM project_metadata WHERE key = ?1").unwrap();
    let mut rows = statement.query([key]).unwrap();
    rows.next().unwrap().map(|r| (r.get(0).unwrap(), r.get(1).unwrap()))
}

mod build;
mod sync;

pub(crate) fn cases(cases: &mut crate::Cases) {
    build::cases(cases);
    sync::cases(cases);
}
