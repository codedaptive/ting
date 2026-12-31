// codechi:test zit
//! A cold build exiting without closing leaves committed WAL frames readable after a writer reopens, and leaves the
//! incomplete mark set with the write count unchanged, since it exits before its finish (server spec rule 56).

use std::io::Write;
use std::path::Path;

use ::store::{IndexCompletion, Store};
use rusqlite::Connection;

use crate::temp_dir::TempDir;
use crate::wal_heal::{run_child, wal_len};

#[test]
fn cold_build_crash_child() {
    let Some(path) = std::env::var_os("CCTING_COLD_BUILD_CRASH_PATH") else {
        return;
    };
    let store = Store::open_writer(Path::new(&path)).unwrap();
    let _: Result<(), _> = store.with_cold_build(|store| {
        store.set_metadata("crash-a", "first", 1)?;
        store.set_metadata("crash-b", "second", 2)?;
        store.set_metadata("crash-c", "third", 3)?;
        let a = "a".repeat(131_072);
        let b = "b".repeat(131_072);
        let mut i = 0;
        while store.wal_size_bytes() <= 1024 * 1024 {
            store.set_metadata("crash-payload", if i % 2 == 0 { &a } else { &b }, i)?;
            i += 1;
        }
        println!("cold-build-child-committed");
        std::io::stdout().flush().unwrap();
        std::process::exit(0);
    });
}

#[test]
fn zit_cold_build_crash_reopens_committed_rows() {
    let dir = TempDir::new("cold-build-crash");
    let path = dir.index();
    Store::open_writer(&path).unwrap().close().unwrap();
    let stdout = run_child("cold_build_crash::cold_build_crash_child", |child| {
        child.env("CCTING_COLD_BUILD_CRASH_PATH", &path);
    });
    assert!(
        stdout.contains("cold-build-child-committed"),
        "child did not reach exit: {stdout}"
    );
    assert!(
        wal_len(&path) > 1024 * 1024,
        "child did not leave a full WAL"
    );
    let store = Store::open_writer(&path).unwrap();
    for (key, value) in [
        ("crash-a", "first"),
        ("crash-b", "second"),
        ("crash-c", "third"),
    ] {
        assert_eq!(store.metadata(key).unwrap().as_deref(), Some(value));
    }
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), 0);
    let db = Connection::open(&path).unwrap();
    let integrity: String = db
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
}
