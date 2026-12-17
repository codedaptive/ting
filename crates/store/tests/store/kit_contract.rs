// codechi:test zit
//! What the store relies on in PersistenceKit (design note, section 6). Each test pins one Kit behaviour, so a
//! Kit update that changes it fails here, not silently in the server:
//! - the Kit's `open` writes to the file: it waits for a writer's lock, which is why a reader skips it;
//! - `SqliteStorage::new` creates a missing file, which is why a reader checks the file exists first;
//! - the connection setup switches a file to WAL, which a reader and the location probe accept;
//! - the writer refuses a newer file before the Kit's `open` writes this version's tables into it;
//! - a reader that skips `open` still reads committed rows exactly while the writer holds a transaction;
//! - the version a reader checks comes from the Kit's ledger, by the store's kit id.

use std::collections::BTreeMap;
use std::path::Path;

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, RowKey, SchemaDeclaration,
    SqliteStorage, Storage, TypedValue,
};
use ::store::schema::store_schema;
use ::store::schema::STORE_KIT_ID;
use ::store::schema::STORE_SCHEMA_VERSION;
use ::store::Store;
use ::store::StoreBatch;
use ::store::StoreError;

use crate::rows::node;
use crate::temp_dir::TempDir;

/// A raw Kit connection to `path`, as a second process would hold one.
fn kit(path: &Path, busy_timeout_secs: f64) -> SqliteStorage {
    let backend = BackendConfiguration::Sqlite {
        path: path.to_str().expect("utf-8 path").to_string(),
        busy_timeout_secs,
    };
    SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).expect("a Kit connection")
}

/// A metadata row, enough to make an uncommitted write.
fn metadata(key: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("key".to_string(), TypedValue::Text(key.to_string())),
        ("value".to_string(), TypedValue::Text("v".to_string())),
        ("updated_at".to_string(), TypedValue::Int(1)),
    ])
}

/// A store at `dir` with one node, closed; then a raw Kit writer opens a transaction, writes one uncommitted metadata
/// row on it, runs `held` while the transaction is open, and commits when `held` returns.
fn with_open_transaction(dir: &TempDir, mut held: impl FnMut()) {
    let store = Store::open_writer(&dir.index()).expect("open the writer");
    let nodes = [node("n1", "kept", "a.rs", 1)];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            ..StoreBatch::default()
        })
        .expect("write");
    store.close().expect("close");
    let writer = kit(&dir.index(), 5.0);
    writer.open(&store_schema()).expect("the writer's open");
    writer
        .transaction(IsolationLevel::Serializable, &mut |transaction| {
            transaction
                .row_store()
                .insert("project_metadata", metadata("uncommitted"))
                .expect("an uncommitted write");
            held();
            Ok(())
        })
        .expect("commit");
}

#[test]
fn the_kits_open_waits_for_a_writers_lock_so_readers_must_skip_it() {
    let dir = TempDir::new("kit-open-writes");
    let mut second = None;
    with_open_transaction(&dir, || {
        // A second connection's `open` needs the write lock (its migration-ledger UPDATE); with a short busy timeout
        // it fails while the writer holds the transaction. If this starts passing, the Kit's open no longer writes,
        // and the reader could call it (see Store::open_reader).
        let connection = kit(&dir.index(), 0.2);
        assert!(
            connection.open(&store_schema()).is_err(),
            "the Kit's open no longer waits for the writer's lock"
        );
        second = Some(connection);
    });
    let second = second.expect("the transaction block ran");
    assert!(second.open(&store_schema()).is_ok());
}

#[test]
fn a_reader_reads_committed_rows_while_the_writer_holds_a_transaction() {
    let dir = TempDir::new("kit-reader-during-write");
    let mut reader = None;
    with_open_transaction(&dir, || {
        let opened = Store::open_reader(&dir.index()).expect("a reader opens during the write");
        // Rows decode exactly without the schema the Kit's open would have given the connection.
        assert_eq!(
            opened.node_by_id("n1").expect("read"),
            Some(node("n1", "kept", "a.rs", 1))
        );
        assert_eq!(opened.metadata("uncommitted").expect("read"), None);
        reader = Some(opened);
    });
    let reader = reader.expect("the transaction block ran");
    assert_eq!(
        reader.metadata("uncommitted").expect("read"),
        Some("v".to_string())
    );
}

#[test]
fn the_kit_creates_a_missing_file_so_a_reader_checks_first() {
    let dir = TempDir::new("kit-creates");
    let path = dir.join("absent.db");
    drop(kit(&path, 1.0));
    assert!(
        path.is_file(),
        "SqliteStorage::new no longer creates a missing file"
    );
    let other = dir.join("other.db");
    assert!(matches!(
        Store::open_reader(&other),
        Err(StoreError::NoIndex { .. })
    ));
    assert!(!other.exists());
}

#[test]
fn the_reader_checks_the_version_recorded_under_the_stores_kit_id() {
    let dir = TempDir::new("kit-version");
    // A Kit file of another kit: the store's version reads 0.
    let foreign = dir.join("foreign.db");
    kit(&foreign, 1.0)
        .open(&SchemaDeclaration::new("someone.else", 3, vec![]))
        .expect("open");
    assert!(matches!(
        Store::open_reader(&foreign),
        Err(StoreError::SchemaVersion { found: 0, .. })
    ));
    // A store a newer Ting recorded at a later version, with none of this version's tables.
    let newer = SchemaDeclaration::new(STORE_KIT_ID, STORE_SCHEMA_VERSION + 1, vec![]);
    kit(&dir.index(), 1.0)
        .open(&newer)
        .expect("record a newer version");
    let found = STORE_SCHEMA_VERSION + 1;
    assert!(
        matches!(Store::open_reader(&dir.index()), Err(StoreError::SchemaVersion { found: f, .. }) if f == found)
    );
    assert!(
        matches!(Store::open_writer(&dir.index()), Err(StoreError::SchemaVersion { found: f, .. }) if f == found)
    );
    // The writer refused before the Kit's open: no table of this version was written into the newer file.
    let rows = kit(&dir.index(), 1.0).row_store();
    assert!(
        rows.count("nodes", None).is_err(),
        "the writer wrote its tables into a newer file"
    );
}

#[test]
fn the_kits_connection_switches_a_file_to_wal_on_connect() {
    let dir = TempDir::new("kit-wal");
    let path = dir.join("empty.db");
    std::fs::write(&path, b"").expect("write");
    drop(kit(&path, 1.0));
    // `PRAGMA journal_mode=WAL` on connect turned the empty file into a WAL database (header bytes 18-19 are 2).
    // A reader or location probe may similarly switch a stray SQLite file to WAL.
    let bytes = std::fs::read(&path).expect("read");
    assert!(
        bytes.len() >= 20 && bytes[18..20] == [2, 2],
        "the Kit's connection no longer switches to WAL"
    );
}
