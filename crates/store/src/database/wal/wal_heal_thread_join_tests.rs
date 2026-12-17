// codechi:test zit
//! `WalHealThread::join`: deliver the worker's report, but never propagate a worker panic; `Store::close`, its user,
//! waits through it for a heal blocked by a pinned reader.

use super::wal_heal_report::WalHealReport;
use super::wal_heal_thread::WalHealThread;

#[test]
fn join_returns_the_workers_report() {
    let report = WalHealReport {
        healed: true,
        before_bytes: 200,
        after_bytes: 0,
    };
    let worker = WalHealThread {
        thread: Some(std::thread::spawn(move || report)),
    };
    assert_eq!(worker.join(), Some(report));
}

#[test]
fn a_worker_panic_has_no_report() {
    let worker = WalHealThread {
        thread: Some(std::thread::spawn(|| panic!("worker panic"))),
    };
    assert!(worker.join().is_none());
}

mod integration {
    use super::super::test_wal::{assert_store_end_waits_for_heal, is_heal_child, run_heal_child};

    #[test]
    fn zit_closing_a_writer_store_waits_for_its_heal() {
        run_heal_child("database::wal::wal_heal_thread_join_tests::integration::zit_store_close_child");
    }

    #[test]
    fn zit_store_close_child() {
        if !is_heal_child() {
            return;
        }
        assert_store_end_waits_for_heal("heal-store-close", |store| store.close().unwrap());
    }
}
