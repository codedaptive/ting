// codechi:test rit
use crate::support::test_shared;
use ::server_host::http::{bind_http_port, find_header, read_http_response, start_http_listener};
use ::shared::test_repo::TempDir;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

// A hang guard, not a timing budget.
const HANG_GUARD: Duration = Duration::from_secs(60);

#[test]
fn zit_a_bad_or_occupied_port_fails_the_bind() {
    let tmp = TempDir::new("http-listener-off");
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = held.local_addr().unwrap().port();
    let held_file = tmp.path.join("held-port");
    std::fs::write(&held_file, port.to_string()).unwrap();
    let bad_file = tmp.path.join("bad-port");
    std::fs::write(&bad_file, "port").unwrap();
    for (file, named) in [(&held_file, format!("port {port}")), (&bad_file, bad_file.display().to_string())] {
        let error = bind_http_port(file).unwrap_err();
        assert!(error.contains(&named), "{error}");
    }
}

#[test]
fn zit_with_no_record_the_port_recorded_is_the_port_the_listener_serves() {
    let tmp = TempDir::new("http-listener-record");
    let file = tmp.path.join("http-port");
    let bound = bind_http_port(&file).unwrap();
    let mut listener = start_http_listener(bound, test_shared().engine, None, Arc::new(AtomicBool::new(false)));
    let recorded: u16 = std::fs::read_to_string(&file).unwrap().trim().parse().unwrap();
    assert_eq!(listener.port, recorded);
    // The server answers on the recorded port: a GET is refused 405 with this process's pid.
    let mut client = TcpStream::connect(("127.0.0.1", recorded)).unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    client.write_all(b"GET /mcp HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    let response = read_http_response(&mut BufReader::new(client)).unwrap();
    assert_eq!(response.status, 405);
    assert_eq!(
        find_header(&response.headers, "Ccting-Server-Pid"),
        Some(std::process::id().to_string().as_str())
    );
    listener.stop();
}
