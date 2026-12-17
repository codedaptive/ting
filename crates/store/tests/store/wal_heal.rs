// codechi:test zit
//! The WAL heal at open: a writer open shrinks a killed session's oversized WAL; a reader open leaves the WAL
//! and the main database file as they were. Each case runs its opens in a child of this test binary, so
//! `CCTING_WAL_HEAL_MB` (read once per process) is set for that child alone.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;
use ::store::Store;

use crate::temp_dir::TempDir;

const MIB: u64 = 1024 * 1024;
const GROW_CHILD: &str = "wal_heal::grow_wal_child";
const OPEN_CHILD: &str = "wal_heal::open_with_idle_connection_child";

fn wal_path(path: &Path) -> PathBuf {
    let mut wal = OsString::from(path);
    wal.push("-wal");
    PathBuf::from(wal)
}

pub(crate) fn wal_len(path: &Path) -> u64 {
    std::fs::metadata(wal_path(path)).map_or(0, |meta| meta.len())
}

/// Runs the exact child test and returns its stdout.
pub(crate) fn run_child(name: &str, configure: impl FnOnce(&mut Command)) -> String {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", name, "--nocapture", "--test-threads=1"]);
    configure(&mut command);
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "child {name} failed: {stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

/// The child exits holding its connection, as a SIGKILL'd writer would: no close, so the WAL survives.
#[test]
fn grow_wal_child() {
    let (Some(path), Some(target)) = (
        std::env::var_os("CCTING_WAL_GROW_PATH"),
        std::env::var("CCTING_WAL_GROW_TARGET").ok(),
    ) else {
        return;
    };
    let path = PathBuf::from(path);
    let target: u64 = target.parse().unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE IF NOT EXISTS junk (id INTEGER PRIMARY KEY, blob BLOB);",
        )
        .unwrap();
    // 16 KiB rows, not the fork's 256 KiB: a 20-row transaction then adds about 0.4 MiB, fine enough for 1 MiB targets.
    let blob = vec![0xab_u8; 16 * 1024];
    while wal_len(&path) < target {
        connection.execute_batch("BEGIN").unwrap();
        for _ in 0..20 {
            connection
                .execute("INSERT INTO junk (blob) VALUES (?1)", [&blob])
                .unwrap();
        }
        connection.execute_batch("COMMIT").unwrap();
    }
    std::mem::forget(connection);
    std::process::exit(0);
}

/// Opens the store as `CCTING_WAL_OPEN_AS` with an idle connection held, so no close is the last one (which would
/// checkpoint and delete the WAL itself), then checks the files while that connection is still open.
#[test]
fn open_with_idle_connection_child() {
    let (Some(path), Ok(open_as)) = (
        std::env::var_os("CCTING_WAL_OPEN_PATH"),
        std::env::var("CCTING_WAL_OPEN_AS"),
    ) else {
        return;
    };
    let path = PathBuf::from(path);
    // Read through a descriptor kept open to the end: closing one would drop this process's locks on the file,
    // including the idle connection's.
    let mut main_file = std::fs::File::open(&path).unwrap();
    let main_bytes = |file: &mut std::fs::File| {
        use std::io::{Read, Seek};
        file.rewind().unwrap();
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).unwrap();
        bytes
    };
    let idle = Connection::open(&path).unwrap();
    // One read takes the shared lock a WAL connection holds until it closes.
    let _: i64 = idle
        .query_row("SELECT COUNT(*) FROM sqlite_master", [], |row| row.get(0))
        .unwrap();
    let wal_before = wal_len(&path);
    let main_before = main_bytes(&mut main_file);
    assert!(wal_before > MIB, "setup: WAL is {wal_before} bytes");
    if open_as == "writer" {
        Store::open_writer(&path).unwrap().close().unwrap();
        let wal_after = wal_len(&path);
        assert!(
            wal_after <= MIB,
            "a writer open must heal the WAL to at most 1 MiB: {wal_before} -> {wal_after} bytes"
        );
    } else {
        Store::open_reader(&path).unwrap().close().unwrap();
        assert_eq!(wal_len(&path), wal_before, "a reader open must not touch the WAL");
        assert!(
            main_bytes(&mut main_file) == main_before,
            "a reader open must not write the main database file"
        );
    }
    let rows: i64 = idle
        .query_row("SELECT COUNT(*) FROM junk", [], |row| row.get(0))
        .unwrap();
    assert!(rows > 0);
    drop(idle);
    drop(main_file);
}

fn oversized_store(label: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(label);
    let path = dir.index();
    Store::open_writer(&path).unwrap().close().unwrap();
    // The child exits without the harness's summary, so the WAL size below is the proof it ran.
    run_child(GROW_CHILD, |child| {
        child
            .env("CCTING_WAL_GROW_PATH", &path)
            .env("CCTING_WAL_GROW_TARGET", (MIB + MIB / 4).to_string());
    });
    assert!(wal_len(&path) > MIB, "the killed writer left {} bytes", wal_len(&path));
    (dir, path)
}

fn open_in_child(path: &Path, open_as: &str) {
    let stdout = run_child(OPEN_CHILD, |child| {
        child
            .env("CCTING_WAL_OPEN_PATH", path)
            .env("CCTING_WAL_OPEN_AS", open_as)
            .env("CCTING_WAL_HEAL_MB", "1");
    });
    assert!(
        stdout.contains("1 passed"),
        "the exact child test did not run: {stdout}"
    );
}

#[test]
fn a_writer_open_heals_an_oversized_wal() {
    let (_dir, path) = oversized_store("wal-heal-writer");
    open_in_child(&path, "writer");
}

#[test]
fn a_reader_open_leaves_an_oversized_wal_and_the_database_alone() {
    let (_dir, path) = oversized_store("wal-heal-reader");
    open_in_child(&path, "reader");
}
