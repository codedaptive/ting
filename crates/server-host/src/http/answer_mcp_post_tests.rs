// codechi:test zit
use super::{answer_mcp_post, find_header};
use super::test_shared::{request, test_shared};
use serde_json::{json, Value};

const JSON: (&str, &str) = ("Content-Type", "application/json");

mod integration {
    use super::*;

    #[test]
    fn initialize_issues_a_session_that_later_posts_use() {
        let shared = test_shared();
        let initialize = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}}).to_string();
        let opened = answer_mcp_post(
            &request("POST", "/mcp", &[JSON, ("Ccting-Tools", "status")], &initialize),
            &shared,
        );
        assert_eq!(opened.status, 200);
        assert_eq!(find_header(&opened.headers, "Content-Type"), Some("application/json"));
        let reply: Value = serde_json::from_slice(&opened.body).unwrap();
        assert_eq!(reply["id"], 1);
        assert_eq!(reply["result"]["serverInfo"]["name"], "ccting");
        let id = find_header(&opened.headers, "Mcp-Session-Id").unwrap().to_string();
        assert_eq!(id.len(), 32);

        let ping = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
        let list = r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#;
        let notification = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        let batch = r#"[{"jsonrpc":"2.0","id":4,"method":"ping"}]"#;
        // The later Ccting-Tools header names explore; the session keeps the status allowlist it opened with.
        let later = [JSON, ("Mcp-Session-Id", id.as_str()), ("Ccting-Tools", "explore")];
        // The media type gates every POST before any session check, with or without a valid session id.
        let session = ("Mcp-Session-Id", id.as_str());
        for (headers, body, status, expected) in [
            (&later[..], ping, 200, Some(json!({"jsonrpc": "2.0", "id": 2, "result": {}}))),
            (&later[..], notification, 202, None),
            (&later[..], batch, 200, Some(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32600, "message": "Invalid Request: not a valid JSON-RPC 2.0 message"}}))),
            (&[JSON][..], ping, 400, None),
            (&[JSON][..], batch, 400, None),
            (&[JSON, ("Mcp-Session-Id", "unknown")][..], ping, 404, None),
            (&[session][..], ping, 415, None),
            (&[session, ("Content-Type", "text/plain")][..], ping, 415, None),
            (&[("Content-Type", "text/plain")][..], initialize.as_str(), 415, None),
            (&[session, ("content-type", "Application/JSON; charset=utf-8")][..], ping, 200, Some(json!({"jsonrpc": "2.0", "id": 2, "result": {}}))),
        ] {
            let response = answer_mcp_post(&request("POST", "/mcp", headers, body), &shared);
            assert_eq!(response.status, status, "{headers:?} {body}");
            match expected {
                Some(expected) => assert_eq!(serde_json::from_slice::<Value>(&response.body).unwrap(), expected, "{body}"),
                None => assert!(response.body.is_empty(), "{body}"),
            }
        }
        let tools = answer_mcp_post(&request("POST", "/mcp", &later, list), &shared);
        let tools: Value = serde_json::from_slice(&tools.body).unwrap();
        let names: Vec<_> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].clone()).collect();
        assert_eq!(names, vec![json!("status")]);
    }
}
