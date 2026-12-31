// codechi:test zit
//! `WalHealThread::start`: only a WAL the writer measured over the threshold gets a background worker.

mod integration {
    use super::super::test_wal::{holder, wal_len, MIB};
    use super::super::wal_heal_thread::WalHealThread;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_below_the_threshold_starts_no_thread() {
        let dir = TestDir::new("heal-thread-small");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB / 4);
        assert!(WalHealThread::start(&path, MIB, wal_len(&path)).join().is_none());
    }

    #[test]
    fn zit_the_writers_measurement_decides_without_a_second_look() {
        let dir = TestDir::new("heal-thread-measured");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        let before = wal_len(&path);
        // The WAL on disk is oversized, but the measurement passed in is under the threshold: no worker runs.
        assert!(WalHealThread::start(&path, MIB, MIB / 2).join().is_none());
        assert_eq!(wal_len(&path), before);
    }

    #[test]
    fn zit_over_the_threshold_heals_on_a_thread() {
        let dir = TestDir::new("heal-thread-oversized");
        let path = dir.join("index.db");
        // Keep an idle connection open so the worker's close cannot delete the WAL.
        let _holder = holder(&path, MIB + MIB / 4);
        let before = wal_len(&path);
        let report = WalHealThread::start(&path, MIB, before)
            .join()
            .expect("the started heal's report");
        assert!(report.healed);
        assert_eq!(report.before_bytes, before);
        assert!(report.after_bytes <= MIB);
        assert!(wal_len(&path) <= MIB);
    }
}
