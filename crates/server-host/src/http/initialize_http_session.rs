use super::test_shared::request;
use super::{answer_http_request, find_header, HttpShared};

pub(super) fn initialize_http_session(shared: &HttpShared) -> String {
    let headers = [("Host", "localhost"), ("Content-Type", "application/json")];
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
    let response = answer_http_request(&request("POST", "/mcp", &headers, body), shared);
    assert_eq!(response.status, 200);
    find_header(&response.headers, "Mcp-Session-Id").unwrap().to_owned()
}
