// codechi:test zit
use super::daemon_reap_dead_clients_tests::start;
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn install_check_records_a_change() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (_tmp, daemon) = start("install-change");
    assert_eq!(daemon.install_change(), None);
    daemon.check_install_every(Duration::from_millis(10), || Some("changed".into()));
    let deadline = Instant::now() + Duration::from_secs(2);
    while daemon.install_change().is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(daemon.install_change().as_deref(), Some("changed"));
    daemon.stop();
}

#[test]
fn install_check_without_change_leaves_no_reason() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (_tmp, daemon) = start("install-none");
    let (tx, rx) = mpsc::channel();
    daemon.check_install_every(Duration::from_millis(10), move || {
        let _ = tx.send(());
        None
    });
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(daemon.install_change(), None);
    daemon.stop();
}

#[test]
fn install_check_does_not_record_a_change_after_stop_begins() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (_tmp, daemon) = start("install-stop");
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    daemon.check_install_every(Duration::from_millis(10), move || {
        entered_tx.send(()).unwrap();
        release_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        done_tx.send(()).unwrap();
        Some("too late".into())
    });
    entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    daemon.stop();
    release_tx.send(()).unwrap();
    done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(daemon.install_change(), None);
}
