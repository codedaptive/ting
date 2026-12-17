// codechi:test zit
use super::test_shared::request;
use super::{read_http_request, HttpRequest};
use std::io::Cursor;

fn read(bytes: &[u8]) -> Result<Option<HttpRequest>, String> {
    read_http_request(&mut Cursor::new(bytes)).map_err(|e| format!("{e:?}"))
}

#[test]
fn requests_are_read_by_content_length_within_the_caps() {
    let many_fields = format!("GET /mcp HTTP/1.1\r\n{}\r\n", "A: b\r\n".repeat(101));
    let long_head = format!("GET /mcp HTTP/1.1\r\nA: {}\r\n\r\n", "x".repeat(64 * 1024));
    let rows: Vec<(&[u8], Result<Option<HttpRequest>, &str>)> = vec![
        (b"", Ok(None)),
        (
            b"POST /mcp?x=1 HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\n\r\n{}",
            Ok(Some(request("POST", "/mcp", &[("Host", "a"), ("Content-Length", "2")], "{}"))),
        ),
        (b"DELETE /mcp HTTP/1.0\nMcp-Session-Id:  id \n\n", Ok(Some(request("DELETE", "/mcp", &[("Mcp-Session-Id", "id")], "")))),
        (b"POST /mcp HTTP/1.1\r\nHost: a\r\n\r\n", Err("LengthRequired")),
        (b"POST /mcp HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n", Err("UnsupportedTransferEncoding")),
        (b"POST /mcp HTTP/1.1\r\nContent-Length: 8388609\r\n\r\n", Err("TooLarge")),
        (b"POST /mcp HTTP/1.1\r\nContent-Length: 99999999999999999999999\r\n\r\n", Err("TooLarge")),
        (many_fields.as_bytes(), Err("TooLarge")),
        (long_head.as_bytes(), Err("TooLarge")),
        (b"GARBAGE\r\n\r\n", Err("Malformed")),
        (b"GET /mcp HTTP/2\r\n\r\n", Err("Malformed")),
        (b"GET  /mcp HTTP/1.1\r\n\r\n", Err("Malformed")),
        (b"GET /mcp HTTP/1.1\r\nNoColon\r\n\r\n", Err("Malformed")),
        (b"GET /mcp HTTP/1.1\r\nA: b\r\n folded\r\n\r\n", Err("Malformed")),
        (b"GET /mcp HTTP/1.1\r\nHost: a", Err("Malformed")),
        (b"POST /mcp HTTP/1.1\r\nContent-Length: 5\r\n\r\nab", Err("Malformed")),
        (b"POST /mcp HTTP/1.1\r\nContent-Length: 2\r\nContent-Length: 3\r\n\r\n{}", Err("Malformed")),
        (b"POST /mcp HTTP/1.1\r\nContent-Length: -2\r\n\r\n{}", Err("Malformed")),
    ];
    for (bytes, expected) in rows {
        let label = String::from_utf8_lossy(&bytes[..bytes.len().min(80)]).into_owned();
        assert_eq!(read(bytes), expected.map_err(String::from), "{label}");
    }
}

#[test]
fn a_keep_alive_connection_yields_each_request_then_none() {
    let mut reader = Cursor::new(b"POST /mcp HTTP/1.1\r\nContent-Length: 1\r\n\r\naPOST /b HTTP/1.1\r\nContent-Length: 0\r\n\r\n".to_vec());
    let paths: Vec<_> = std::iter::from_fn(|| read_http_request(&mut reader).unwrap())
        .map(|r| (r.path, r.body))
        .collect();
    assert_eq!(paths, vec![("/mcp".to_string(), b"a".to_vec()), ("/b".to_string(), Vec::new())]);
}
