// codechi:test zit
use super::{write_http_response, HttpResponse};

#[test]
fn responses_are_written_with_reason_headers_length_and_body() {
    let json = HttpResponse {
        status: 200,
        headers: vec![("Content-Type".into(), "application/json".into()), ("Mcp-Session-Id".into(), "abc".into())],
        body: b"{}".to_vec(),
    };
    for (response, expected) in [
        (json, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: abc\r\nContent-Length: 2\r\n\r\n{}"),
        (HttpResponse::empty(202), "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\n\r\n"),
        (HttpResponse::empty(411), "HTTP/1.1 411 Length Required\r\nContent-Length: 0\r\n\r\n"),
        (HttpResponse::empty(413), "HTTP/1.1 413 Content Too Large\r\nContent-Length: 0\r\n\r\n"),
        (HttpResponse::empty(501), "HTTP/1.1 501 Not Implemented\r\nContent-Length: 0\r\n\r\n"),
        (HttpResponse::empty(299), "HTTP/1.1 299 \r\nContent-Length: 0\r\n\r\n"),
    ] {
        let mut written = Vec::new();
        write_http_response(&mut written, &response).unwrap();
        assert_eq!(String::from_utf8(written).unwrap(), expected);
    }
}
