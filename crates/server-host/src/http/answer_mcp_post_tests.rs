// codechi:test zit
use super::{answer_mcp_post, find_header};
use super::test_shared::{request, test_shared};
use serde_json::{json, Value};

const JSON: (&str, &str) = ("Content-Type", "application/json");

mod integration {
    use super::*;
    use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
    use ::shared::test_repo::TempDir;
    use std::sync::Arc;

    struct Record;

    impl Tool for Record {
        fn name(&self) -> &str { "node" }
        fn definition(&self) -> Value { json!({"name":"node", "inputSchema":{"type":"object"}}) }
        fn call(&self, _: &ToolCall) -> Result<ToolResult, String> { Err("no session".into()) }
        fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
            session.savings.unwrap().record(&call.project_path, "node", 1, 0);
            Ok(ToolResult::text("recorded"))
        }
    }

    #[test]
    fn initialize_queues_registered_overlay_without_waiting() {
        use crate::engine::engine_ensure_start_tests::Probe;
        use crate::engine::engine_registered_overlay_open_tests::overlay;

        let temp = TempDir::new("http-open-build");
        let root = temp.path.canonicalize().unwrap().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let state = temp.path.join("state");
        overlay(&state, &root, &temp.path.join("base"), None, None);
        let probe = Probe::new(Some(state));
        let mut shared = test_shared();
        shared.engine = probe.engine.clone();
        let launch = root.clone();
        let status = probe.prompt(move |_| {
            let headers = [JSON, ("Ccting-Launch-Dir", launch.to_str().unwrap())];
            let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
            answer_mcp_post(&request("POST", "/mcp", &headers, init), &shared).status
        });
        assert_eq!(status, 200);
        probe.expect(&root, &root, None);
    }

    #[test]
    fn initialize_sets_the_key_for_later_tool_calls() {
        let state = TempDir::new("http-savings");
        let root = state.path.to_str().unwrap();
        let mut shared = test_shared();
        let engine = Arc::get_mut(&mut shared.engine).unwrap();
        engine.savings_dir = Some(state.path.clone());
        Arc::get_mut(&mut engine.registry).unwrap().register(Box::new(Record));
        let headers = [JSON, ("Ccting-Launch-Dir", root), ("Ccting-Session", "team")];
        let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
        let opened = answer_mcp_post(&request("POST", "/mcp", &headers, init), &shared);
        let id = find_header(&opened.headers, "Mcp-Session-Id").unwrap();
        let later = [JSON, ("Mcp-Session-Id", id), ("Ccting-Session", "other")];
        let call = json!({"jsonrpc":"2.0", "id":2, "method":"tools/call",
            "params":{"name":"node", "arguments":{"projectPath":root}}});
        answer_mcp_post(&request("POST", "/mcp", &later, &call.to_string()), &shared);
        let log = std::fs::read_to_string(state.join("savings.jsonl")).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&log).unwrap()["session"], "team");
    }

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
