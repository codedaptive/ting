use crate::recovery::{child, child_path, crash, wal_len, MIB};
use crate::temp_dir::TempDir;
use rusqlite::Connection;
use std::io::{Read, Seek};
use std::path::Path;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;
use store_handle::Store;

/// Leave a committed WAL behind, then reopen with another connection holding the file open.
/// This prevents a last close from masking a missed checkpoint or deleting the WAL.
fn oversized_store(check: impl FnOnce(&Path, &Connection)) {
    let Some(path) = child_path() else {
        let dir = TempDir::new("wal-heal");
        let path = dir.index();
        Store::open_writer(&path).unwrap().close().unwrap();
        child(&path, "grow", true);
        assert!(wal_len(&path) > MIB);
        child(&path, "open", false);
        return;
    };
    let db = Connection::open(&path).unwrap();
    if std::env::var("CCTING_RECOVERY_PHASE").unwrap() == "grow" {
        db.execute_batch(
            "PRAGMA wal_autocheckpoint=0; CREATE TABLE junk(data BLOB);
                          INSERT INTO junk VALUES(zeroblob(1310720));",
        )
        .unwrap();
        crash();
    }
    let rows = || db.query_row("SELECT count(*) FROM junk", [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(rows(), 1);
    assert!(wal_len(&path) > MIB);
    check(&path, &db);
    assert_eq!(rows(), 1);
}

#[test]
fn a_writer_open_heals_an_oversized_wal() {
    oversized_store(|path, _| {
        Store::open_writer(path).unwrap().close().unwrap();
        assert!(wal_len(path) <= MIB);
    });
}

#[test]
fn a_reader_open_leaves_an_oversized_wal_and_the_database_alone() {
    oversized_store(|path, _| {
        // Keep one descriptor for both reads so closing it cannot release the idle connection's locks.
        let mut file = std::fs::File::open(path).unwrap();
        let mut bytes = || {
            file.rewind().unwrap();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            data
        };
        let before = bytes();
        let wal_before = wal_len(path);
        Store::open_reader(path).unwrap().close().unwrap();
        assert_eq!(wal_len(path), wal_before);
        assert!(bytes() == before, "reader wrote the main database");
    });
}

#[test]
fn zit_dropping_a_writer_store_waits_for_its_heal() {
    oversized_store(|path, reader| {
        reader.execute_batch("BEGIN; SELECT count(*) FROM junk").unwrap();
        let path = path.to_owned();
        let (opened, opening) = channel();
        let (done, dropped) = channel();
        let dropper = std::thread::spawn(move || {
            let store = Store::open_writer(&path).unwrap();
            opened.send(()).unwrap();
            drop(store);
            done.send(wal_len(&path)).unwrap();
        });
        opening.recv_timeout(Duration::from_secs(5)).expect("open should return with the reader pinned");
        assert_eq!(dropped.recv_timeout(Duration::from_millis(100)), Err(RecvTimeoutError::Timeout));
        reader.execute_batch("COMMIT").unwrap();
        assert!(dropped.recv_timeout(Duration::from_secs(5)).unwrap() <= MIB);
        dropper.join().unwrap();
    });
}
