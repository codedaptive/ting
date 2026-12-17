// codechi:test zit
//! `WalHealThread`: a guard with no worker thread drops at once and joins to no report.

use super::wal_heal_thread::WalHealThread;

#[test]
fn a_guard_without_a_thread_drops_and_joins_to_none() {
    drop(WalHealThread { thread: None });
    assert!(WalHealThread { thread: None }.join().is_none());
}
