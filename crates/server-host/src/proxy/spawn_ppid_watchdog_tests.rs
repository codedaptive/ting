// codechi:test zut
use super::spawn_ppid_watchdog;
use std::sync::mpsc;
use std::time::Duration;

fn ppid_is_one() -> u32 {
    1
}

#[test]
fn reports_a_changed_parent_once() {
    let (tx, rx) = mpsc::channel();
    spawn_ppid_watchdog(42, None, Duration::from_millis(5), ppid_is_one, move |r| {
        tx.send(r).unwrap()
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(3)).unwrap(),
        "ppid 42 -> 1"
    );
}

// `true` is a unix command.
#[cfg(unix)]
#[test]
fn a_dead_host_is_reported_and_a_steady_parent_is_not() {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let (tx, rx) = mpsc::channel();
    spawn_ppid_watchdog(
        1,
        Some(dead),
        Duration::from_millis(5),
        ppid_is_one,
        move |r| tx.send(r).unwrap(),
    );
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(3)).unwrap(),
        format!("host pid {dead} exited")
    );
    let (tx, rx) = mpsc::channel::<String>();
    spawn_ppid_watchdog(1, None, Duration::from_millis(5), ppid_is_one, move |r| {
        tx.send(r).unwrap()
    });
    assert!(rx.recv_timeout(Duration::from_millis(50)).is_err());
}
