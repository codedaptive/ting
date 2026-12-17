// codechi:test zit
//! `WAL_HEAL_THRESHOLD_BYTES`: the resolved `CCTING_WAL_HEAL_MB`, read once per process.

use std::process::Command;

use super::resolve_wal_heal_bytes::resolve_wal_heal_bytes;
use super::wal_heal_threshold_bytes::WAL_HEAL_THRESHOLD_BYTES;

const CHILD: &str = "database::wal::wal_heal_threshold_bytes_tests::configured_child";

#[test]
fn is_the_environment_resolved() {
    let configured = std::env::var("CCTING_WAL_HEAL_MB").ok();
    assert_eq!(
        *WAL_HEAL_THRESHOLD_BYTES,
        resolve_wal_heal_bytes(configured.as_deref())
    );
}

#[test]
fn reads_ccting_wal_heal_mb() {
    // A child gets its own environment, so this process's threshold is never changed under another test.
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD, "--nocapture", "--test-threads=1"])
        .env("CCTING_WAL_HEAL_MB", "2")
        .env("CCTING_WAL_THRESHOLD_CHILD", "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "child failed: {stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("1 passed"), "the exact child test did not run: {stdout}");
}

#[test]
fn configured_child() {
    if std::env::var_os("CCTING_WAL_THRESHOLD_CHILD").is_none() {
        return;
    }
    assert_eq!(*WAL_HEAL_THRESHOLD_BYTES, 2 * 1024 * 1024);
}
