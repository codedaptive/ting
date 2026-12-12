#![cfg(unix)]

use super::{probe_lock_endpoint, EndpointProbe};
use crate::daemon::ServerLock;
use ::shared::test_repo::TempDir;
use std::io::Write;
use std::os::unix::net::UnixListener;
use std::time::Duration;

mod integration {
    use super::*;

    #[test]
    fn distinguishes_a_missing_socket_from_silence_and_an_identity_match() {
        use EndpointProbe::{Free, Proven, Silent};
        let tmp = TempDir::new("ep");
        let lock = ServerLock {
            pid: 42,
            version: "1.0".into(),
            socket_path: tmp.join("s").display().to_string(),
            started_at: 1,
            state_dir: tmp.path.display().to_string(),
            state_id: "1:2".into(),
        };
        let wait = Duration::from_secs(1);
        assert_eq!(probe_lock_endpoint(&lock, wait), Free);
        let listener = UnixListener::bind(&lock.socket_path).unwrap();
        assert_eq!(probe_lock_endpoint(&lock, Duration::from_millis(30)), Silent);
        drop(listener.accept().unwrap());
        for (hello, expected) in [
            (r#"{"pid":42,"ccting":"1.0"}"#, Proven),
            (r#"{"pid":43,"ccting":"1.0"}"#, Silent),
            (r#"{"pid":42,"ccting":"2.0"}"#, Silent),
        ] {
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let (mut peer, _) = listener.accept().unwrap();
                    writeln!(peer, "{hello}").unwrap();
                });
                assert_eq!(probe_lock_endpoint(&lock, wait), expected, "{hello}");
            });
        }
    }
}
