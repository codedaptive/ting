// codechi:test zit
use super::{answer_http_request, find_header};
use super::test_shared::{request, test_shared};

mod integration {
    use super::*;

    #[test]
    fn each_check_answers_its_status_and_every_response_names_the_server_pid() {
        let shared = test_shared();
        let host = ("Host", "127.0.0.1:7777");
        let json = ("Content-Type", "application/json");
        let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
        for (method, path, headers, body, status, allow) in [
            ("POST", "/mcp", vec![], ping, 400, None),
            ("POST", "/mcp", vec![("Host", "evil.example")], ping, 403, None),
            ("POST", "/mcp", vec![host, ("Origin", "http://evil.example")], ping, 403, None),
            ("POST", "/mcp", vec![host, ("Origin", "null")], ping, 403, None),
            ("POST", "/other", vec![host, ("Origin", "http://localhost:3000")], ping, 404, None),
            ("GET", "/mcp", vec![host], "", 405, Some("POST, DELETE")),
            ("PUT", "/mcp", vec![host], "", 405, Some("POST, DELETE")),
            ("POST", "/mcp", vec![host, json], ping, 400, None),
            ("POST", "/mcp", vec![host, ("Content-Type", "application/json; charset=utf-8")], ping, 400, None),
            ("POST", "/mcp", vec![("host", "LOCALHOST"), json], r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#, 200, None),
            ("DELETE", "/mcp", vec![host], "", 400, None),
        ] {
            let response = answer_http_request(&request(method, path, &headers, body), &shared);
            let row = format!("{method} {path} {headers:?}");
            assert_eq!(response.status, status, "{row}");
            assert_eq!(find_header(&response.headers, "Allow"), allow, "{row}");
            assert_eq!(find_header(&response.headers, "Ccting-Server-Pid"), Some("4242"), "{row}");
        }
    }
}
