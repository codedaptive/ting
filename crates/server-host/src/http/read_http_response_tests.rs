// codechi:test zit
use super::{read_http_response, HttpResponse};
use std::io::Cursor;

#[test]
fn responses_are_read_by_content_length() {
    let ok = HttpResponse {
        status: 200,
        headers: vec![("Content-Type".into(), "application/json".into()), ("Content-Length".into(), "2".into())],
        body: b"{}".to_vec(),
    };
    let no_content = HttpResponse { status: 204, headers: vec![("Content-Length".into(), "0".into())], body: Vec::new() };
    let rows: Vec<(&[u8], Result<HttpResponse, &str>)> = vec![
        (b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}", Ok(ok)),
        (b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n", Ok(no_content)),
        (b"HTTP/1.1 299\r\n\r\n", Ok(HttpResponse::empty(299))),
        (b"", Err("Io(Kind(UnexpectedEof))")),
        (b"HTTP/1.1 20 OK\r\n\r\n", Err("Malformed")),
        (b"SPDY/3 200 OK\r\n\r\n", Err("Malformed")),
        (b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n", Err("UnsupportedTransferEncoding")),
        (b"HTTP/1.1 200 OK\r\nContent-Length: 8388609\r\n\r\n", Err("TooLarge")),
    ];
    for (bytes, expected) in rows {
        let read = read_http_response(&mut Cursor::new(bytes)).map_err(|e| format!("{e:?}"));
        assert_eq!(read, expected.map_err(String::from), "{}", String::from_utf8_lossy(bytes));
    }
}
