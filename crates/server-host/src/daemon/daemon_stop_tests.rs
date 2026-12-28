// codechi:test zit
use super::daemon_start_tests::{engine, seed_overdue, MaintenanceBuilder};
use super::{Daemon, ServerPaths};
use ::shared::test_repo::TempDir;

mod integration {
    use super::*;

    #[test]
    fn stop_abandons_blocked_maintenance_without_recording_after_release() {
        let _measurement = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("daemon-maintenance-blocked");
        seed_overdue(&tmp.path);
        let path = tmp.join(crate::maintenance::MAINTENANCE_RECORD_FILE);
        let prior = std::fs::read(&path).unwrap();
        let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
        let (entered, received) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel();
        let (dropped, drop_received) = std::sync::mpsc::channel();
        let fake = std::sync::Arc::new(MaintenanceBuilder {
            calls: std::sync::atomic::AtomicUsize::new(0),
            entered,
            release: Some(std::sync::Mutex::new(released)),
            dropped: Some(dropped),
        });
        let daemon = Daemon::start(&paths, engine().with_builder(fake), "1", None).unwrap();
        received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        let (stopped, stop_received) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            daemon.stop();
            drop(daemon);
            stopped.send(()).unwrap();
        });
        stop_received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        release.send(()).unwrap();
        drop_received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        assert_eq!(std::fs::read(path).unwrap(), prior);
    }

    #[test]
    fn daemon_stop_calls_measurement_end_and_waits_for_it() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("daemon-stop-measurement");
        let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
        let (end, held) = crate::engine::held_measurement_end::HeldMeasurementEnd::new();
        let engine = crate::engine::Engine {
            end_measurements: end,
            ..engine()
        };
        let daemon = Daemon::start(&paths, engine, "1", None).unwrap();
        held.assert_stop_waits(move || daemon.stop());
    }
}
