// codechi:test zit
//! Real loopback TCP, one connection: the exchange's contract is what goes over the socket.

use crate::support::request;
use ::server_host::http::{find_header, http_exchange, read_http_request, write_http_response, HttpResponse};
use std::io::BufReader;
use std::net::TcpListener;
use std::time::Duration;

// A hang guard, not a timing budget.
const HANG_GUARD: Duration = Duration::from_secs(60);

#[test]
fn zit_the_request_goes_to_127_0_0_1_with_host_length_and_close_and_one_response_comes_back() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(HANG_GUARD)).unwrap();
        let received = read_http_request(&mut BufReader::new(stream.try_clone().unwrap())).unwrap().unwrap();
        let reply = HttpResponse {
            status: 200,
            headers: vec![("Mcp-Session-Id".into(), "abc".into())],
            body: b"{\"ok\":1}".to_vec(),
        };
        write_http_response(&mut &stream, &reply).unwrap();
        received
    });
    let sent = request("POST", "/mcp", &[("Mcp-Session-Id", "abc")], "{}");
    let response = http_exchange(port, &sent, Some(HANG_GUARD)).unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(find_header(&response.headers, "Mcp-Session-Id"), Some("abc"));
    assert_eq!(response.body, b"{\"ok\":1}");
    let host = format!("127.0.0.1:{port}");
    let expected = request(
        "POST",
        "/mcp",
        &[("Mcp-Session-Id", "abc"), ("Host", &host), ("Content-Length", "2"), ("Connection", "close")],
        "{}",
    );
    assert_eq!(server.join().unwrap(), expected);
}
