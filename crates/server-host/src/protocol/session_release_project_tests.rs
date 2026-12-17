// codechi:test rit
use ::server_core::protocol::fake_tool::echo;
use super::Session;
use ::server_core::protocol::ToolRegistry;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::sync::Arc;

fn reply(session: &Session, params: Value) -> Value {
    let line =
        json!({"jsonrpc": "2.0", "id": 3, "method": "ccting/releaseProject", "params": params});
    serde_json::from_str(&session.handle_line(&line.to_string()).unwrap()).unwrap()
}

#[test]
fn releases_a_held_project_whatever_the_sessions_anchor() {
    let tmp = TempDir::new("release-req");
    let engine = Arc::new(Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    ));
    drop(engine.projects.open(&tmp.path).unwrap());
    // No anchor: the request is not a tool call, so the repo anchor does not apply.
    let session = Session::shared(None, &[], engine.clone());
    assert_eq!(
        reply(&session, json!({"root": tmp.path})),
        json!({"jsonrpc": "2.0", "id": 3, "result": {"released": true}})
    );
    assert!(engine.projects.roots().is_empty());
    // A root the engine does not hold is released too: there is nothing left to let go of.
    assert_eq!(
        reply(&session, json!({"root": "/not/held"}))["result"],
        json!({"released": true})
    );
}

#[test]
fn a_missing_or_blank_root_is_invalid_params() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    let session = Session::new(None, &[], registry);
    for params in [
        json!({}),
        json!({"root": " "}),
        json!({"root": 4}),
        Value::Null,
    ] {
        assert_eq!(
            reply(&session, params.clone())["error"],
            json!({"code": -32602, "message": "Missing root"}),
            "{params}"
        );
    }
}
