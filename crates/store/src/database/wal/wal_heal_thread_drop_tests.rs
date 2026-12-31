// codechi:test zit
//! Dropping the worker guard, alone or as a writer `Store`'s field, waits for a heal blocked by a pinned reader.

mod integration {
    use std::sync::mpsc::{channel, RecvTimeoutError};
    use std::time::Duration;

    use super::super::heal_oversized_wal::pause_after_first_pass;
    use super::super::test_wal::{
        assert_store_end_waits_for_heal, holder, is_heal_child, pinning_reader, run_heal_child,
        wal_len, MIB,
    };
    use super::super::wal_heal_thread::WalHealThread;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_drop_joins_the_blocked_heal() {
        let dir = TestDir::new("heal-thread-drop");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB + MIB / 4);
        let (reached, release) = pause_after_first_pass(&path);
        let reader = pinning_reader(&path);
        let heal = WalHealThread::start(&path, MIB, wal_len(&path));
        assert_eq!(reached.recv_timeout(Duration::from_secs(10)), Ok(0));
        let (started_tx, started_rx) = channel();
        let (done_tx, done_rx) = channel();
        let dropped_path = path.clone();
        let dropper = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            drop(heal);
            done_tx.send(wal_len(&dropped_path)).unwrap();
        });
        started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        // The worker stays at the gate until released, so a completion event here would mean drop did not join.
        assert_eq!(
            done_rx.recv_timeout(Duration::from_millis(100)),
            Err(RecvTimeoutError::Timeout)
        );
        reader.execute_batch("COMMIT").unwrap();
        release.send(()).unwrap();
        assert!(done_rx.recv_timeout(Duration::from_secs(5)).unwrap() <= MIB);
        dropper.join().unwrap();
        assert!(wal_len(&path) <= MIB);
    }

    #[test]
    fn zit_dropping_a_writer_store_waits_for_its_heal() {
        run_heal_child("database::wal::wal_heal_thread_drop_tests::integration::zit_store_drop_child");
    }

    #[test]
    fn zit_store_drop_child() {
        if !is_heal_child() {
            return;
        }
        assert_store_end_waits_for_heal("heal-store-drop", drop);
    }
}
