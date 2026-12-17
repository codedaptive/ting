// codechi:test zit
//! Test-only: WAL files with frames in them, grown by a connection kept open or by a writer child that exits holding
//! its connection (as a SIGKILL'd session does), so the WAL survives it; and the Store-boundary check that a writer's
//! close or drop waits for its background heal, run in a child with a 1 MiB heal threshold.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

use rusqlite::Connection;

use super::heal_oversized_wal::{flight_waiters, pause_after_first_pass};
use super::wal_heal_threshold_bytes::WAL_HEAL_THRESHOLD_BYTES;
use crate::test_dir::TestDir;
use crate::Store;

pub(super) const MIB: u64 = 1024 * 1024;

const GROW_CHILD: &str = "database::wal::test_wal::integration::zit_grow_wal_child";

/// Set in a lifecycle child, so its test body runs only there.
const HEAL_CHILD: &str = "CCTING_WAL_HEAL_CHILD";

/// Wait for the exact flight state, bounded so a missing waiter is an assertion failure. Call it only while the
/// worker is held at its gate, so the flight cannot end during the wait.
pub(super) fn wait_for_flight(path: &Path, waiters: usize) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let observed = flight_waiters(path);
        if observed == Some(waiters) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "expected {waiters} flight waiters, observed {observed:?}"
        );
        std::thread::yield_now();
    }
}

/// A read transaction holding a WAL snapshot until COMMIT.
pub(super) fn pinning_reader(path: &Path) -> Connection {
    let reader = Connection::open(path).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let _: i64 = reader
        .query_row("SELECT COUNT(*) FROM junk", [], |row| row.get(0))
        .unwrap();
    reader
}

/// `<path>-wal`.
pub(super) fn wal_path(path: &Path) -> PathBuf {
    let mut wal = OsString::from(path);
    wal.push("-wal");
    PathBuf::from(wal)
}

/// The WAL's length on disk, 0 when absent.
pub(super) fn wal_len(path: &Path) -> u64 {
    std::fs::metadata(wal_path(path)).map_or(0, |meta| meta.len())
}

/// Write `junk` rows on `connection` until the WAL at `path` reaches `target_bytes`, with automatic checkpoints off
/// so nothing folds the frames back.
fn grow_wal(connection: &Connection, path: &Path, target_bytes: u64) {
    connection
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE IF NOT EXISTS junk (id INTEGER PRIMARY KEY, blob BLOB);",
        )
        .unwrap();
    // 16 KiB rows, not the fork's 256 KiB: a 20-row transaction then adds about 0.4 MiB, fine enough for 1 MiB targets.
    let blob = vec![0xab_u8; 16 * 1024];
    while wal_len(path) < target_bytes {
        connection.execute_batch("BEGIN").unwrap();
        for _ in 0..20 {
            connection
                .execute("INSERT INTO junk (blob) VALUES (?1)", [&blob])
                .unwrap();
        }
        connection.execute_batch("COMMIT").unwrap();
    }
}

/// A connection, now idle, that grew the WAL at `path` to at least `target_bytes`. While it stays open no other
/// close is the last one, which would checkpoint and delete the WAL.
pub(super) fn holder(path: &Path, target_bytes: u64) -> Connection {
    let connection = Connection::open(path).unwrap();
    grow_wal(&connection, path, target_bytes);
    connection
}

/// A `holder` that then deleted every `junk` row in one more commit, so the database has freelist pages a VACUUM
/// would reclaim.
pub(super) fn holder_with_freelist(path: &Path, target_bytes: u64) -> Connection {
    let connection = holder(path, target_bytes);
    connection.execute_batch("DELETE FROM junk").unwrap();
    connection
}

/// `(freelist_count, page_count)` as `connection` reads them now: a VACUUM would empty the freelist and shrink the
/// page count.
pub(super) fn freelist_and_pages(connection: &Connection) -> (i64, i64) {
    let pragma = |name: &str| -> i64 {
        connection
            .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .unwrap()
    };
    (pragma("freelist_count"), pragma("page_count"))
}

/// An idle connection on an existing database. Its one read takes the shared lock a WAL connection holds until it
/// closes, so no other close is the last one.
pub(super) fn idle(path: &Path) -> Connection {
    let connection = Connection::open(path).unwrap();
    let _: i64 = connection
        .query_row("SELECT COUNT(*) FROM sqlite_master", [], |row| row.get(0))
        .unwrap();
    connection
}

/// Grow the WAL at `path` to at least `target_bytes` in a child process that then dies holding its connection.
pub(super) fn grow_wal_then_kill(path: &Path, target_bytes: u64) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", GROW_CHILD, "--nocapture", "--test-threads=1"])
        .env("CCTING_WAL_GROW_PATH", path)
        .env("CCTING_WAL_GROW_TARGET", target_bytes.to_string())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "grow child failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // The child exits without the harness's summary, so the WAL size is the proof it ran.
    assert!(wal_len(path) >= target_bytes, "the child left {} bytes", wal_len(path));
}

/// Whether this process is a child `run_heal_child` started.
pub(super) fn is_heal_child() -> bool {
    std::env::var_os(HEAL_CHILD).is_some()
}

/// Run the exact test `name` of this binary in a child with `CCTING_WAL_HEAL_MB=1` (the threshold is read once per
/// process), requiring that it ran, so a name that matches nothing cannot pass.
pub(super) fn run_heal_child(name: &str) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env("CCTING_WAL_HEAL_MB", "1")
        .env(HEAL_CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "child {name} failed: {stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("1 passed"), "the exact child test did not run: {stdout}");
}

/// A writer open returns while its heal is in flight, and `end` (close or drop, on another thread) returns only
/// after the heal does: the heal is held at its gate after its first pass, so `end` is still waiting until released.
pub(super) fn assert_store_end_waits_for_heal(label: &str, end: impl FnOnce(Store) + Send + 'static) {
    assert_eq!(*WAL_HEAL_THRESHOLD_BYTES, MIB, "the child's heal threshold");
    let dir = TestDir::new(label);
    let path = dir.join("index.db");
    Store::open_writer(&path).unwrap().close().unwrap();
    grow_wal_then_kill(&path, MIB + MIB / 4);
    let _idle = idle(&path);
    let (reached, release) = pause_after_first_pass(&path);
    let reader = pinning_reader(&path);
    // Open on another thread: a heal run inside the open would be held at the gate and fail this wait, not hang.
    let opened_path = path.clone();
    let (store_tx, store_rx) = channel();
    std::thread::spawn(move || store_tx.send(Store::open_writer(&opened_path).unwrap()));
    let store = store_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("open_writer did not return while its heal was held");
    assert_eq!(reached.recv_timeout(Duration::from_secs(10)), Ok(0));
    assert_eq!(flight_waiters(&path), Some(0));
    let (done_tx, done_rx) = channel();
    let ender = std::thread::spawn(move || {
        end(store);
        done_tx.send(()).unwrap();
    });
    // The worker stays at the gate until released, so a completion event here would mean `end` did not wait.
    assert_eq!(
        done_rx.recv_timeout(Duration::from_millis(100)),
        Err(RecvTimeoutError::Timeout),
        "the store ended while its heal was still held"
    );
    // COMMIT but keep the reader open: closing it could make the Kit's close the last one, which deletes the WAL.
    reader.execute_batch("COMMIT").unwrap();
    release.send(()).unwrap();
    done_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    ender.join().unwrap();
    assert_eq!(flight_waiters(&path), None);
    assert!(wal_len(&path) <= MIB, "the heal left {} bytes", wal_len(&path));
}

mod integration {
    use std::path::PathBuf;

    use rusqlite::Connection;

    use super::grow_wal;

    #[test]
    fn zit_grow_wal_child() {
        let (Some(path), Ok(target)) = (
            std::env::var_os("CCTING_WAL_GROW_PATH"),
            std::env::var("CCTING_WAL_GROW_TARGET"),
        ) else {
            return;
        };
        let path = PathBuf::from(path);
        let connection = Connection::open(&path).unwrap();
        grow_wal(&connection, &path, target.parse().unwrap());
        std::mem::forget(connection);
        std::process::exit(0);
    }
}
