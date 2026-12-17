// codechi:test zit
//! A failed `COMMIT`: the Kit lowers its transaction depth
//! before `COMMIT` runs, so a failed `COMMIT` would leave SQLite's transaction open with the write lock held. The
//! store recovers: its next write commits, and a second process can take the write lock afterwards.

use std::path::Path;

use persistence_kit::Storage;
use ::store::schema::store_schema;
use ::store::Store;
use ::store::StoreBatch;
use ::store::StoreError;

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

/// Make deleting node `id` fail at `COMMIT`: a raw connection adds a table whose foreign key to `nodes(id)` is
/// deferred to `COMMIT` and a row in it pinning `id`.
fn pin_node_until_commit(db: &Path, id: &str) {
    let raw = rusqlite::Connection::open(db).expect("a raw connection");
    raw.execute_batch(
        "CREATE TABLE pin (node TEXT REFERENCES nodes(id) DEFERRABLE INITIALLY DEFERRED)",
    )
    .expect("create the pin table");
    raw.execute("INSERT INTO pin (node) VALUES (?1)", [id])
        .expect("pin the node");
}

fn write_file(store: &Store, id: &str, path: &str) -> Result<(), StoreError> {
    let nodes = [node(id, id, path, 1)];
    let files = [file(path, "h")];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            files: &files,
            ..StoreBatch::default()
        })
        .map(|_| ())
}

#[test]
fn after_a_failed_commit_the_next_write_commits_and_the_lock_is_free() {
    let dir = TempDir::new("failed-commit");
    let store = Store::open_writer(&dir.index()).expect("open the writer");
    write_file(&store, "n1", "a.rs").expect("write a.rs");
    pin_node_until_commit(&dir.index(), "n1");

    let failed = store.delete_file_rows("a.rs");
    assert!(matches!(failed, Err(StoreError::Kit(_))), "{failed:?}");
    write_file(&store, "n2", "b.rs").expect("the next write commits");

    // Another connection takes the write lock within a short busy timeout: nothing is left holding it.
    let other = persistence_kit::SqliteStorage::new(persistence_kit::EstateConfiguration::new(
        persistence_kit::RowKey::nil(),
        persistence_kit::BackendConfiguration::Sqlite {
            path: dir.index().to_str().expect("utf-8").into(),
            busy_timeout_secs: 1.0,
        },
    ))
    .expect("a second connection");
    other
        .open(&store_schema())
        .expect("the writer holds no transaction, so the Kit's open takes the lock");
    store.close().expect("close the writer");

    let reader = Store::open_reader(&dir.index()).expect("a reader");
    let counts = reader.counts().expect("counts");
    assert_eq!((counts.nodes, counts.files), (2, 2), "n1 kept, n2 written");
}
