#![cfg(unix)]
// codechi:test rit

// A real Unix listener and the bounded poll: an integration test (rule 11).
mod integration {
    use super::super::listener_ready;
    use ::shared::test_repo::TempDir;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn zit_ready_only_with_a_pending_connection_and_no_stop() {
        // (case, connect first, stop flag set, expected)
        let rows = [
            ("pending connection", true, false, true),
            ("no connection", false, false, false),
            ("stop set with pending connection", true, true, false),
        ];
        for (case, connect, stop, expected) in rows {
            let tmp = TempDir::new("listener-ready");
            let path = tmp.join("s.sock");
            let listener = UnixListener::bind(&path).unwrap();
            let _client = connect.then(|| UnixStream::connect(&path).unwrap());
            let stopping = AtomicBool::new(stop);
            assert_eq!(listener_ready(&listener, &stopping), expected, "{case}");
        }
    }
}
