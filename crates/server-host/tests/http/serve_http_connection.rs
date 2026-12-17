// codechi:test rit
//! Real loopback TCP, one connection per row: `serve_http_connection` takes a `TcpStream`.

use crate::support::test_shared;
use ::server_host::http::{find_header, read_http_response, serve_http_connection};
use ::server_host::maintenance::LastCall;
use std::io::{BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

// A hang guard, not a timing budget.
const HANG_GUARD: Duration = Duration::from_secs(60);

#[test]
fn zit_requests_are_answered_in_turn_until_close_and_each_stamps_activity() {
    let get = "GET /mcp HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let close = "DELETE /mcp HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive, Close\r\n\r\n";
    let pipelined = format!("{get}{close}");
    // Each row: what the client sends before shutting its side, the (status, Connection) of each response,
    // and whether `engine.last_call` was stamped.
    for (sent, expected, stamped) in [
        (pipelined.as_str(), vec![(405, None), (400, Some("close"))], true),
        ("BROKEN\r\n\r\n", vec![(400, Some("close"))], false),
        ("POST /mcp HTTP/1.1\r\nHost: localhost\r\n\r\n", vec![(411, Some("close"))], false),
        ("", vec![], false),
    ] {
        let mut shared = test_shared();
        let mut engine = Arc::try_unwrap(shared.engine).ok().unwrap();
        engine.last_call = Arc::new(LastCall::new(0));
        shared.engine = Arc::new(engine);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client.set_read_timeout(Some(HANG_GUARD)).unwrap();
        let (stream, _) = listener.accept().unwrap();
        let server = std::thread::spawn(move || {
            let served = serve_http_connection(stream, &shared);
            (served, shared.engine.last_call.at())
        });
        client.write_all(sent.as_bytes()).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut reader = BufReader::new(client);
        let mut answered = Vec::new();
        for _ in &expected {
            let response = read_http_response(&mut reader).unwrap();
            assert_eq!(find_header(&response.headers, "Ccting-Server-Pid"), Some("4242"), "{sent:?}");
            answered.push((response.status, find_header(&response.headers, "Connection").map(String::from)));
        }
        let expected: Vec<_> = expected.into_iter().map(|(s, c)| (s, c.map(String::from))).collect();
        assert_eq!(answered, expected, "{sent:?}");
        assert_eq!(reader.read(&mut [0]).unwrap(), 0, "the server closed after the last response: {sent:?}");
        let (served, last_call) = server.join().unwrap();
        served.unwrap();
        assert_eq!(last_call > 0, stamped, "{sent:?}");
    }
}

#[test]
fn zit_a_refused_client_still_sending_reads_the_whole_refusal_then_eof() {
    // A POST without Content-Length, its body larger than the server's read buffer so bytes stay unread when
    // it refuses, and the client's write side left open: the 411 arrives whole and the close is a clean EOF.
    let mut sent = b"POST /mcp HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec();
    sent.extend_from_slice(&[b'x'; 32 * 1024]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let (stream, _) = listener.accept().unwrap();
    let server = std::thread::spawn(move || serve_http_connection(stream, &test_shared()));
    client.write_all(&sent).unwrap();
    let mut reader = BufReader::new(client);
    let response = read_http_response(&mut reader).unwrap();
    assert_eq!(response.status, 411);
    assert_eq!(find_header(&response.headers, "Connection"), Some("close"));
    assert_eq!(find_header(&response.headers, "Ccting-Server-Pid"), Some("4242"));
    assert_eq!(reader.read(&mut [0]).unwrap(), 0, "the server closed with an EOF, not a reset");
    server.join().unwrap().unwrap();
}
