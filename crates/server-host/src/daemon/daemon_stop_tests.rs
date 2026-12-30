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

    #[cfg(unix)]
    #[test]
    fn zit_stop_delivers_the_reply_of_the_call_in_flight_before_it_tears_down() {
        use super::super::serve_connection_tests::BlockingTool;
        use crate::engine::Engine;
        use ::server_core::projects::{open_fake_project, OpenProjects};
        use ::server_core::protocol::ToolRegistry;
        use serde_json::{json, Value};
        use std::io::{BufRead, BufReader, Read, Write};
        use std::os::unix::net::UnixStream;
        use std::sync::{mpsc, Arc, Mutex};
        use std::time::Duration;

        const HANG_GUARD: Duration = Duration::from_secs(60);
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("daemon-stop-in-flight");
        let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
        let (entered, called) = mpsc::channel();
        let (release, proceed) = mpsc::channel();
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(BlockingTool { entered, release: Mutex::new(proceed) }));
        let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
        let daemon = Arc::new(Daemon::start(&paths, engine, "1", None).unwrap());
        let greeted = || {
            let stream = UnixStream::connect(&daemon.socket_path).unwrap();
            stream.set_read_timeout(Some(HANG_GUARD)).unwrap();
            let mut reader = BufReader::new(stream);
            reader.read_line(&mut String::new()).unwrap();
            reader
        };
        let mut busy = greeted();
        let mut idle = greeted();
        let root = env!("CARGO_MANIFEST_DIR");
        writeln!(busy.get_mut(), "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": root})).unwrap();
        writeln!(busy.get_mut(), "{}", json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": root}}})).unwrap();
        called.recv_timeout(HANG_GUARD).unwrap();
        let (stopped, stop_returned) = mpsc::channel();
        let stopping = daemon.clone();
        std::thread::spawn(move || {
            stopping.stop();
            stopped.send(()).unwrap();
        });
        assert_eq!(idle.read(&mut [0u8; 1]).unwrap(), 0, "the drain closes an idle connection first");
        assert!(stop_returned.try_recv().is_err(), "stop returned with a call in flight");
        release.send(()).unwrap();
        let mut reply = String::new();
        busy.read_line(&mut reply).unwrap();
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["id"], json!(9));
        assert_eq!(reply["result"]["content"][0]["text"], json!("done"));
        stop_returned.recv_timeout(HANG_GUARD).unwrap();
        assert!(!paths.pid_file.exists());
        assert!(!daemon.socket_path.exists());
    }
}
