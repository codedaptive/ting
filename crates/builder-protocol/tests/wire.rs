use builder_protocol::*;
use index_data::{IndexPhase, IndexProgress};
use serde_json::{json, Value};

#[test]
fn every_root_operation_keeps_a_named_folder_and_omits_a_default_folder() {
    for mut request in [
        json!({"op":"ensure","projectPath":"/p","anchorRoot":"/a"}),
        json!({"op":"seedWorktree","projectPath":"/p"}),
        json!({"op":"release","root":"/p"}),
        json!({"op":"caughtUp","root":"/p"}),
        json!({"op":"sync","root":"/p"}),
        json!({"op":"syncPaths","root":"/p","paths":["a.rs"]}),
        json!({"op":"catchUpLayer","root":"/p","timeoutMs":99}),
        json!({"op":"register","root":"/p","base":"/b","kind":"overlay"}),
        json!({"op":"init","root":"/p"}),
        json!({"op":"index","root":"/p","quiet":true}),
        json!({"op":"index","root":"/p"}),
        json!({"op":"removeIndex","root":"/p"}),
    ] {
        request["id"] = json!(27);
        let mut input = request.clone();
        input["folder"] = Value::Null;
        assert_eq!(BuilderRequest::from_line(&request.to_string()).unwrap().id(), 27);
        let default = BuilderRequest::from_line(&input.to_string()).unwrap();
        assert_eq!(default.id(), 27);
        assert_eq!(serde_json::to_value(default).unwrap(), request);
        request["folder"] = json!("alternate");
        let named = BuilderRequest::from_line(&request.to_string()).unwrap();
        assert_eq!(serde_json::to_value(named).unwrap(), request);
    }
}

#[test]
fn malformed_requests_fail_but_a_non_string_anchor_is_ignored() {
    for line in ["not json", r#"{"op":"sync","id":2}"#, r#"{"op":"other","id":3}"#] {
        assert!(BuilderRequest::from_line(line).is_err());
    }
    let request = BuilderRequest::from_line(r#"{"op":"ensure","projectPath":"/p","id":1,"anchorRoot":3}"#).unwrap();
    assert!(matches!(request, BuilderRequest::Ensure { anchor_root: None, .. }));
}

#[test]
fn a_progress_push_identifies_its_request_without_becoming_a_reply() {
    let progress =
        IndexProgress { phase: IndexPhase::Parsing, current: 2, total: 3, current_file: Some("x\ny".into()) };
    let push = BuilderToServer::Push(BuilderPush::Progress { request: 7, progress });
    let line = push.to_line();
    assert!(line.ends_with('\n'));
    assert_eq!(line.lines().count(), 1);
    let mut value: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        value,
        json!({"op":"progress","request":7,"progress":{"phase":"parsing","current":2,"total":3,"currentFile":"x\ny"}})
    );
    assert_eq!(serde_json::from_value::<BuilderToServer>(value.clone()).unwrap(), push);
    value["progress"]["phase"] = json!("unknown");
    assert!(serde_json::from_value::<BuilderToServer>(value).is_err());
}

#[test]
fn rootless_requests() {
    for op in ["cleanUpQueue", "runMaintenance"] {
        for id in [0, u64::MAX] {
            let value = json!({"op":op,"id":id});
            let request = BuilderRequest::from_line(&format!("  {value}\n")).unwrap();
            assert_eq!(request.id(), id);
            assert_eq!(serde_json::to_value(request).unwrap(), value);
        }
    }
}

#[test]
fn reply_lines() {
    for value in [
        json!({"id":0,"ok":true}),
        json!({"id":7,"ok":true,"result":{"path":"a\nb"}}),
        json!({"id":8,"ok":false,"error":"x\ny","errorName":"NotHeldError"}),
    ] {
        let reply: BuilderToServer = serde_json::from_value(value.clone()).unwrap();
        assert!(matches!(reply, BuilderToServer::Reply(_)));
        let line = reply.to_line();
        assert!(line.ends_with('\n'));
        assert_eq!(line.lines().count(), 1);
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), value);
    }
}
