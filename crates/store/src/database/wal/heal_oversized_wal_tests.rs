// codechi:test zit
//! `heal_oversized_wal`: an oversized WAL can be folded and truncated; a small one is left alone;
//! busy passes do not fail the open; concurrent callers share a heal; no heal vacuums.

use std::path::Path;
use std::time::Duration;

use super::heal_oversized_wal::{
    flight_waiters, heal_oversized_wal, last_heal_passes, pause_after_first_pass,
    refuse_next_heal,
};
use super::test_wal::{
    freelist_and_pages, grow_wal_then_kill, holder, holder_with_freelist, idle, pinning_reader,
    wait_for_flight, wal_len, MIB,
};
use super::wal_heal_report::WalHealReport;
use crate::test_dir::TestDir;

/// The last flight for `path` made `count` passes, each starting at least the 300 ms backoff after the previous
/// one ended. A pass ends after its checkpoint and any gate, so neither can stand in for the sleep.
fn assert_spaced_passes(path: &Path, count: usize) {
    let passes = last_heal_passes(path).expect("a finished flight's passes");
    assert_eq!(passes.len(), count);
    for (k, pair) in passes.windows(2).enumerate() {
        let gap = pair[1].0.duration_since(pair[0].1);
        assert!(
            gap >= Duration::from_millis(300),
            "pass {} started {gap:?} after pass {k} ended",
            k + 1
        );
    }
}

#[test]
fn a_missing_database_is_left_alone() {
    let dir = TestDir::new("heal-missing");
    let path = dir.join("index.db");
    let report = heal_oversized_wal(&path, MIB);
    assert!(!report.healed);
    assert_eq!((report.before_bytes, report.after_bytes), (0, 0));
    assert!(!path.exists());
}

mod integration {
    use super::*;

    // This test uses a child process.
    #[test]
    fn heals_the_ratchet_killed_sessions_leave() {
        let dir = TestDir::new("heal-ratchet");
        let path = dir.join("index.db");
        // Session 1 dies mid-write: the WAL survives it.
        grow_wal_then_kill(&path, MIB / 2);
        let after_first_kill = wal_len(&path);
        // Session 2 appends to the same file: nothing ever shrank it.
        grow_wal_then_kill(&path, MIB + MIB / 4);
        let after_second_kill = wal_len(&path);
        assert!(after_second_kill > after_first_kill);
        assert!(after_second_kill > MIB);

        let idle_connection = idle(&path);
        let report = heal_oversized_wal(&path, MIB);
        assert!(report.healed);
        assert_eq!(report.before_bytes, after_second_kill);
        assert_eq!(report.after_bytes, wal_len(&path));
        assert!(wal_len(&path) < MIB);
        let rows: i64 = idle_connection
            .query_row("SELECT COUNT(*) FROM junk", [], |row| row.get(0))
            .unwrap();
        assert!(rows > 0);
    }

    #[test]
    fn zit_leaves_a_small_wal_alone() {
        let dir = TestDir::new("heal-small");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB / 4);
        let before = wal_len(&path);
        let report = heal_oversized_wal(&path, MIB);
        assert_eq!(
            report,
            WalHealReport {
                healed: false,
                before_bytes: before,
                after_bytes: before,
            }
        );
        assert!(report.before_bytes <= MIB);
        assert_eq!(wal_len(&path), before);
    }

    #[test]
    fn zit_a_busy_pass_leaves_the_wal_for_the_next_open() {
        // The worker's 2 s checkpoint busy timeout, three passes
        let dir = TestDir::new("heal-busy");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        let _reader = pinning_reader(&path);
        let before = wal_len(&path);
        let report = heal_oversized_wal(&path, MIB);
        assert!(!report.healed);
        assert_eq!(report.before_bytes, before);
        assert!(report.after_bytes > MIB);
        assert_spaced_passes(&path, 3);
    }

    #[test]
    fn zit_transient_contention_is_healed_on_the_second_pass_after_backoff() {
        let dir = TestDir::new("heal-transient-contention");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        let (reached, release) = pause_after_first_pass(&path);
        let reader = pinning_reader(&path);
        let worker_path = path.clone();
        let worker = std::thread::spawn(move || heal_oversized_wal(&worker_path, MIB));
        assert_eq!(reached.recv_timeout(Duration::from_secs(10)), Ok(0));
        // The worker is held after its busy first pass; COMMIT but keep the reader open, so its close is not the last.
        reader.execute_batch("COMMIT").unwrap();
        release.send(()).unwrap();
        let report = worker.join().unwrap();
        assert!(report.healed);
        assert!(report.after_bytes <= MIB);
        assert_eq!(flight_waiters(&path), None);
        assert_spaced_passes(&path, 2);
    }

    #[test]
    fn zit_a_refused_pass_leaves_the_heal_unhealed_without_panicking() {
        let dir = TestDir::new("heal-refused");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        let before = wal_len(&path);
        // Refuse this path's next heal without manufacturing a disk-full filesystem or racing Kit state.
        refuse_next_heal(&path);
        assert_eq!(
            heal_oversized_wal(&path, MIB),
            WalHealReport {
                healed: false,
                before_bytes: before,
                after_bytes: before,
            }
        );
        assert_spaced_passes(&path, 3);
        assert_eq!(wal_len(&path), before);
    }

    #[test]
    fn zit_concurrent_callers_share_one_pass() {
        let dir = TestDir::new("heal-single-flight");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        // Hold the first caller's worker at the gate until the second caller is known to wait on its flight.
        let (reached, release) = pause_after_first_pass(&path);
        let reader = pinning_reader(&path);
        let first_path = path.clone();
        let first = std::thread::spawn(move || heal_oversized_wal(&first_path, MIB));
        assert_eq!(reached.recv_timeout(Duration::from_secs(10)), Ok(0));
        let second_path = path.clone();
        let second = std::thread::spawn(move || heal_oversized_wal(&second_path, MIB));
        wait_for_flight(&path, 1);
        reader.execute_batch("COMMIT").unwrap();
        release.send(()).unwrap();
        let first = first.join().unwrap();
        let second = second.join().unwrap();
        assert_eq!(first, second);
        assert!(first.healed);
        assert!(first.after_bytes <= MIB);
    }

    #[test]
    fn zit_a_finished_flight_does_not_cache_its_report() {
        let dir = TestDir::new("heal-fresh-measurement");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        let first = heal_oversized_wal(&path, MIB);
        assert!(first.healed);
        assert_eq!(flight_waiters(&path), None);

        let measured = wal_len(&path);
        let next = heal_oversized_wal(&path, MIB);
        assert_eq!(
            next,
            WalHealReport {
                healed: false,
                before_bytes: measured,
                after_bytes: measured,
            }
        );
        assert_ne!(next, first);
    }

    #[test]
    fn zit_a_heal_does_not_vacuum() {
        let dir = TestDir::new("heal-no-vacuum");
        let path = dir.join("index.db");
        let holder = holder_with_freelist(&path, MIB + MIB / 4);
        let before = freelist_and_pages(&holder);
        assert!(before.0 > 0, "the fixture left no freelist pages");
        let report = heal_oversized_wal(&path, MIB);
        assert!(report.healed);
        assert!(wal_len(&path) <= MIB);
        assert_eq!(freelist_and_pages(&holder), before);
    }
}
