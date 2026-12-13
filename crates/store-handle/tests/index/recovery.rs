//! Run the same test in a child so an abrupt exit skips every SQLite destructor.
use crate::temp_dir::TempDir;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use store_handle::Store;
use store_schema::BULK_WINDOW_INDEXES;
use store_types::IndexCompletion;

pub(crate) const MIB: u64 = 1024 * 1024;
const CRASH: i32 = 86;

pub(crate) fn wal_len(path: &Path) -> u64 {
    std::fs::metadata(path.with_extension("db-wal")).unwrap().len()
}

/// The WAL threshold is read once per process. An exact filter matching no test must fail too.
pub(crate) fn child(path: &Path, phase: &str, crash: bool) {
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CCTING_RECOVERY_PATH", path)
        .env("CCTING_RECOVERY_PHASE", phase)
        .env("CCTING_WAL_HEAL_MB", "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let ok = if crash {
        output.status.code() == Some(CRASH)
    } else {
        output.status.success() && stdout.contains("1 passed")
    };
    assert!(ok, "{name} ({phase}): {}\n{stdout}\n{stderr}", output.status);
}

pub(crate) fn child_path() -> Option<PathBuf> {
    std::env::var_os("CCTING_RECOVERY_PATH").map(PathBuf::from)
}

pub(crate) fn crash() -> ! {
    std::process::exit(CRASH)
}

#[test]
fn zit_cold_build_crash_reopens_committed_rows() {
    let rows = [("crash-a", "first"), ("crash-b", "second"), ("crash-c", "third")];
    if let Some(path) = child_path() {
        let writer = Store::open_writer(&path).unwrap();
        writer
            .with_cold_build::<()>(|store| {
                for (key, value) in rows {
                    store.set_metadata(key, value, 1)?;
                }
                store.set_metadata("crash-payload", &"a".repeat(1_310_720), 2)?;
                crash()
            })
            .unwrap();
        return;
    }

    let dir = TempDir::new("cold-build-crash");
    let path = dir.index();
    Store::open_writer(&path).unwrap().close().unwrap();
    child(&path, "cold", true);
    assert!(wal_len(&path) > MIB);
    let store = Store::open_writer(&path).unwrap();
    for (key, value) in rows {
        assert_eq!(store.metadata(key).unwrap().as_deref(), Some(value));
    }
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), 0);
    let db = Connection::open(&path).unwrap();
    let integrity: String = db.query_row("PRAGMA integrity_check", [], |row| row.get(0)).unwrap();
    assert_eq!(integrity, "ok");
}

fn indexes(path: &Path) -> Vec<(String, String, Option<String>)> {
    let db = Connection::open(path).unwrap();
    let mut query =
        db.prepare("SELECT name, tbl_name, sql FROM sqlite_master WHERE type='index' ORDER BY name").unwrap();
    query.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap().collect::<Result<_, _>>().unwrap()
}

#[test]
fn zit_bulk_index_window_crash_is_healed_by_writer_open() {
    if let Some(path) = child_path() {
        Store::open_writer(&path).unwrap().with_bulk_index_window::<()>(|_| crash()).unwrap();
        return;
    }
    let dir = TempDir::new("bulk-window-crash");
    let path = dir.index();
    Store::open_writer(&path).unwrap().close().unwrap();
    let fresh = indexes(&path);
    child(&path, "bulk", true);
    let remaining: Vec<_> =
        fresh.iter().filter(|row| !BULK_WINDOW_INDEXES.contains(&row.0.as_str())).cloned().collect();
    assert_eq!(remaining.len() + BULK_WINDOW_INDEXES.len(), fresh.len());
    assert_eq!(indexes(&path), remaining);
    let _writer = Store::open_writer(&path).unwrap();
    assert_eq!(indexes(&path), fresh);
}

#[test]
fn zit_recreate_busy_retries_without_rerunning_closure() {
    let dir = TempDir::new("retry-recreate");
    let path = dir.index();
    let store = Store::open_writer_with_busy_timeout(&path, Duration::ZERO).unwrap();
    let holder = Connection::open(&path).unwrap();
    let mut calls = 0;
    let mut locked_at = None;
    // Keep the lock through all five waits. This avoids racing a timer against SQLite's recreate.
    let result = store.with_bulk_index_window(|_| {
        calls += 1;
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        locked_at = Some(Instant::now());
        Ok(42)
    });
    let error = result.unwrap_err();
    assert!(error.is_busy(), "{error:?}");
    assert_eq!(calls, 1);
    assert!(locked_at.unwrap().elapsed() >= Duration::from_millis(31));
    holder.execute_batch("ROLLBACK").unwrap();
}
