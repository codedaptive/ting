use super::daemon_reap_dead_clients_tests::start;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn exit_when_idle_every_records_the_reason_after_a_tick() {
    let _measurements = ::repo_state::measurement_test_lock();
    let guard = Duration::from_secs(5);
    for (label, seconds, standing, empty, remove, expected) in [
        ("idle", 601, false, true, false, Some("idle")),
        ("early", 599, false, true, false, None),
        ("standing", 601, true, true, false, None),
        ("busy", 601, false, false, false, None),
        ("gone", 0, true, false, true, Some("state dir gone")),
    ] {
        let (tmp, daemon) = start(label);
        let clock = Arc::new(Mutex::new(Instant::now()));
        let reader = clock.clone();
        let (advance, tick) = mpsc::channel();
        let (entered, ready) = mpsc::channel();
        daemon.exit_when_idle_every(
            move || {
                entered.send(()).unwrap();
                tick.recv_timeout(guard).unwrap();
            },
            move || *reader.lock().unwrap(),
            standing,
            move || empty,
        );
        ready.recv_timeout(guard).unwrap();
        *clock.lock().unwrap() += Duration::from_secs(seconds);
        if remove {
            std::fs::remove_dir_all(&tmp.path).unwrap();
        }
        advance.send(()).unwrap();
        let pass = ready.recv_timeout(guard);
        let reason = daemon.idle_exit();
        daemon.stop();
        if pass.is_ok() {
            advance.send(()).unwrap();
        }
        assert_ne!(pass, Err(mpsc::RecvTimeoutError::Timeout), "{label}");
        assert_eq!(reason, expected, "{label}");
    }
}
