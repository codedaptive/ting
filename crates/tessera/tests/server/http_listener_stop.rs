// codechi:test zit

mod fake_tool;
#[allow(dead_code)]
mod fixture;
mod http_fixture;

use fixture::TempDir;
use http_fixture::{Server, HTTP_TEST_PORTS};
use std::net::{TcpListener, TcpStream, UdpSocket};

#[test]
fn zit_http_binds_the_recorded_port_loopback_only_and_stops_listening_on_stop() {
    let width = HTTP_TEST_PORTS.end - HTTP_TEST_PORTS.start;
    let (tmp, server, port) = (0..32).find_map(|attempt| {
        let port = u16::try_from(HTTP_TEST_PORTS.start + (std::process::id() % width + attempt) % width).unwrap();
        let tmp = TempDir::new("http-port");
        std::fs::write(tmp.path.join("http-port"), format!("{port}\n")).unwrap();
        let server = Server::try_start(&tmp.path).ok()?;
        Some((tmp, server, port))
    }).expect("HTTP server could not bind a non-ephemeral port after 32 attempts");
    assert_eq!(server.port(&tmp.path), port);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok());
    let non_loopback = UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("192.0.2.1:9")?;
            socket.local_addr()
        })
        .ok()
        .map(|addr| addr.ip())
        .filter(|ip| !ip.is_loopback() && !ip.is_unspecified());
    let ip = non_loopback.expect("no non-loopback address: the loopback-only check (server spec, HTTP binds 127.0.0.1 only) cannot run without a route to 192.0.2.1");
    assert!(TcpStream::connect((ip, port)).is_err(), "HTTP listener is reachable at {ip}");
    assert_eq!(TcpListener::bind(("127.0.0.1", port)).unwrap_err().kind(), std::io::ErrorKind::AddrInUse);
    server.0.stop();
    let after_stop = TcpStream::connect(("127.0.0.1", port)).err().map(|error| error.kind());
    assert_eq!(after_stop, Some(std::io::ErrorKind::ConnectionRefused), "the HTTP listener on {port} still accepts after stop");
}
