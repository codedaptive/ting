// codechi:test zit
//! `WalHealThread::idle`: no worker and no report.

use super::wal_heal_thread::WalHealThread;

#[test]
fn idle_has_no_thread_and_no_report() {
    assert!(WalHealThread::idle().join().is_none());
}
