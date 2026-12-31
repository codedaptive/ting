use super::test_shared::test_shared;
use ccsrv_daemon::Drain;
use std::time::Duration;

#[test]
fn http_and_socket_share_admission_and_in_flight_work() {
    let socket = Drain::new();
    let mut shared = test_shared();
    shared.sessions.drain = socket.clone();
    let http = shared.transport();
    let request = http.drain.enter().unwrap();
    assert_eq!(socket.in_flight(), 1);
    drop(request);
    assert_eq!(socket.in_flight(), 0);
    socket.stop(Duration::ZERO, Duration::ZERO);
    assert!(http.drain.enter().is_none());
}
