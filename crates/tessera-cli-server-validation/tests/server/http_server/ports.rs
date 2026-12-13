use super::*;

pub(super) fn zit_http_binds_the_recorded_port_loopback_only_and_stops_listening_on_stop() {
    let width = HTTP_TEST_PORTS.end - HTTP_TEST_PORTS.start;
    let (tmp, server, port) = (0..32).find_map(|attempt| {
        let port = u16::try_from(HTTP_TEST_PORTS.start + (std::process::id() % width + attempt) % width).unwrap();
        let tmp = TempDir::new("http-port");
        std::fs::write(tmp.path.join("http-port"), format!("{port}\n")).unwrap();
        let server = Server::start(&tmp.path);
        if server.0.http_port.is_none() {
            return None;
        }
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
    if let Some(ip) = non_loopback {
        assert!(TcpStream::connect((ip, port)).is_err(), "HTTP listener is reachable at {ip}");
    } else {
        eprintln!("No non-loopback address available; skipping non-loopback reachability check");
    }
    assert_eq!(TcpListener::bind(("127.0.0.1", port)).unwrap_err().kind(), std::io::ErrorKind::AddrInUse);
    server.0.stop();
    // Stop joins the accept loop, which owns the listener, so the listener is closed when stop returns and a
    // connect to the port is refused. Re-binding the port is not checked: spec item 20 promises nothing about the
    // port after stop, and whether a bind succeeds depends on what else holds that port.
    let after_stop = TcpStream::connect(("127.0.0.1", port)).err().map(|error| error.kind());
    assert_eq!(after_stop, Some(std::io::ErrorKind::ConnectionRefused), "the HTTP listener on {port} still accepts after stop");
}

pub(super) fn zit_http_uses_an_existing_port_record() {
    // The server binds exactly the recorded port, with no fallback (spec :93), so this test cannot hold the port
    // for it and makes one attempt: a port lost to another program fails here, naming the port. The port sits half
    // of HTTP_TEST_PORTS past the loopback test's first try, out of reach of its 32 tries.
    let width = HTTP_TEST_PORTS.end - HTTP_TEST_PORTS.start;
    let port = u16::try_from(HTTP_TEST_PORTS.start + (std::process::id() % width + width / 2) % width).unwrap();
    let tmp = TempDir::new("http-record");
    std::fs::write(tmp.path.join("http-port"), format!("{port}\n")).unwrap();
    let server = Server::start(&tmp.path);
    assert_eq!(server.0.http_port, Some(port), "HTTP server did not bind the recorded port {port}");
    assert_eq!(server.port(&tmp.path), port);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok(), "nothing answers on the recorded port {port}");
}
