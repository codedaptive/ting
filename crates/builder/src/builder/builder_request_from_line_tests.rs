// codechi:test zit
use super::BuilderRequest;
use crate::registry::ProjectKind;

#[test]
fn each_op_reads_by_the_forks_names() {
    let read = |line: &str| BuilderRequest::from_line(line).unwrap();
    assert_eq!(
        read(r#"{"id":9,"op":"queuePlace","root":"/p"}"#),
        BuilderRequest::QueuePlace { id: 9, root: "/p".into(), folder: None, ask: false }
    );
    assert_eq!(
        read(r#"{"id":1,"op":"ensure","projectPath":"/p/src","anchorRoot":"/p"}"#),
        BuilderRequest::Ensure { id: 1, project_path: "/p/src".into(), anchor_root: Some("/p".into()), folder: None }
    );
    assert_eq!(read(r#"{"id":2,"op":"caughtUp","root":"/p"}"#), BuilderRequest::CaughtUp { id: 2, root: "/p".into(), folder: None });
    assert_eq!(read(r#"{"id":3,"op":"sync","root":"/p"}"#), BuilderRequest::Sync { id: 3, root: "/p".into(), folder: None });
    assert_eq!(read("{\"id\":4,\"op\":\"release\",\"root\":\"/p\"}\n"), BuilderRequest::Release { id: 4, root: "/p".into(), folder: None });
    assert_eq!(
        read(r#"{"id":5,"op":"seedWorktree","projectPath":"/p/w"}"#),
        BuilderRequest::SeedWorktree { id: 5, project_path: "/p/w".into(), folder: None }
    );
    assert_eq!(
        read(r#"{"id":3,"op":"syncPaths","root":"/r","paths":["src/a.rs"]}"#),
        BuilderRequest::SyncPaths { id: 3, root: "/r".into(), paths: vec!["src/a.rs".into()], folder: None }
    );
    assert_eq!(
        read(r#"{"id":8,"op":"register","root":"/r","base":"/b","kind":"overlay"}"#),
        BuilderRequest::Register { id: 8, root: "/r".into(), base: "/b".into(), kind: ProjectKind::Overlay, folder: None }
    );
    assert_eq!(
        read(r#"{"id":7,"op":"catchUpLayer","root":"/r","timeoutMs":50}"#),
        BuilderRequest::CatchUpLayer { id: 7, root: "/r".into(), timeout_ms: 50, folder: None }
    );
}

#[test]
fn an_anchor_that_is_not_a_string_is_no_anchor() {
    for anchor in ["5", "null", "{\"x\":1}"] {
        let line = format!(r#"{{"id":1,"op":"ensure","projectPath":"/p","anchorRoot":{anchor}}}"#);
        assert_eq!(
            BuilderRequest::from_line(&line).unwrap(),
            BuilderRequest::Ensure { id: 1, project_path: "/p".into(), anchor_root: None, folder: None },
            "{anchor}"
        );
    }
    let without = BuilderRequest::Ensure { id: 1, project_path: "/p".into(), anchor_root: None, folder: None };
    assert_eq!(serde_json::to_string(&without).unwrap(), r#"{"op":"ensure","id":1,"projectPath":"/p"}"#);
}

#[test]
fn each_root_naming_op_reads_its_folder_and_an_absent_or_null_one_as_the_default() {
    let alt = || Some("cg-alt".to_string());
    let rows = [
        (
            r#"{"op":"syncPlace","id":3,"root":"/r","folder":"alt"}"#,
            BuilderRequest::SyncPlace { id: 3, root: "/r".into(), folder: Some("alt".into()) },
        ),
        (
            r#"{"op":"syncPlace","id":3,"root":"/r"}"#,
            BuilderRequest::SyncPlace { id: 3, root: "/r".into(), folder: None },
        ),
        (
            r#"{"id":19,"op":"sessionStart","projectPath":"/p","folder":"cg-alt"}"#,
            BuilderRequest::SessionStart { id: 19, project_path: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":1,"op":"ensure","projectPath":"/p","folder":"cg-alt"}"#,
            BuilderRequest::Ensure {
                id: 1,
                project_path: "/p".into(),
                anchor_root: None,
                folder: alt(),
            },
        ),
        (
            r#"{"id":2,"op":"seedWorktree","projectPath":"/p","folder":"cg-alt"}"#,
            BuilderRequest::SeedWorktree { id: 2, project_path: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":3,"op":"caughtUp","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::CaughtUp { id: 3, root: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":4,"op":"sync","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::Sync { id: 4, root: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":5,"op":"syncPaths","root":"/p","paths":[],"folder":"cg-alt"}"#,
            BuilderRequest::SyncPaths {
                id: 5,
                root: "/p".into(),
                paths: vec![],
                folder: alt(),
            },
        ),
        (
            r#"{"id":6,"op":"catchUpLayer","root":"/p","timeoutMs":5,"folder":"cg-alt"}"#,
            BuilderRequest::CatchUpLayer {
                id: 6,
                root: "/p".into(),
                timeout_ms: 5,
                folder: alt(),
            },
        ),
        (
            r#"{"id":16,"op":"catchUpStart","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::CatchUpStart { id: 16, root: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":17,"op":"layerState","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::LayerState { id: 17, root: "/p".into(), folder: alt(), ask: false },
        ),
        (
            r#"{"id":18,"op":"layerState","root":"/p"}"#,
            BuilderRequest::LayerState { id: 18, root: "/p".into(), folder: None, ask: false },
        ),
        (
            r#"{"id":7,"op":"release","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::Release { id: 7, root: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":8,"op":"register","root":"/p","base":"/b","kind":"overlay","folder":"cg-alt"}"#,
            BuilderRequest::Register {
                id: 8,
                root: "/p".into(),
                base: "/b".into(),
                kind: ProjectKind::Overlay,
                folder: alt(),
            },
        ),
        (
            r#"{"id":9,"op":"init","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::Init { id: 9, root: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":10,"op":"index","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::Index { id: 10, root: "/p".into(), folder: alt(), quiet: false },
        ),
        (
            r#"{"id":14,"op":"index","root":"/p","quiet":true}"#,
            BuilderRequest::Index { id: 14, root: "/p".into(), folder: None, quiet: true },
        ),
        (
            r#"{"id":15,"op":"index","root":"/p"}"#,
            BuilderRequest::Index { id: 15, root: "/p".into(), folder: None, quiet: false },
        ),
        (
            r#"{"id":11,"op":"removeIndex","root":"/p","folder":"cg-alt"}"#,
            BuilderRequest::RemoveIndex { id: 11, root: "/p".into(), folder: alt() },
        ),
        (
            r#"{"id":12,"op":"sync","root":"/p"}"#,
            BuilderRequest::Sync { id: 12, root: "/p".into(), folder: None },
        ),
        (
            r#"{"id":13,"op":"release","root":"/p","folder":null}"#,
            BuilderRequest::Release { id: 13, root: "/p".into(), folder: None },
        ),
    ];
    for (line, expected) in rows {
        assert_eq!(BuilderRequest::from_line(line).unwrap(), expected, "{line}");
    }
    let named = BuilderRequest::Sync { id: 4, root: "/p".into(), folder: alt() };
    let written = serde_json::to_string(&named).unwrap();
    assert_eq!(written, r#"{"op":"sync","id":4,"root":"/p","folder":"cg-alt"}"#);
    let default = BuilderRequest::Sync { id: 4, root: "/p".into(), folder: None };
    assert_eq!(serde_json::to_string(&default).unwrap(), r#"{"op":"sync","id":4,"root":"/p"}"#);
    let quiet = BuilderRequest::Index { id: 4, root: "/p".into(), folder: None, quiet: true };
    assert_eq!(serde_json::to_string(&quiet).unwrap(), r#"{"op":"index","id":4,"root":"/p","quiet":true}"#);
    let loud = BuilderRequest::Index { id: 4, root: "/p".into(), folder: None, quiet: false };
    assert_eq!(serde_json::to_string(&loud).unwrap(), r#"{"op":"index","id":4,"root":"/p"}"#);
}

#[test]
fn an_unknown_op_or_a_missing_field_is_an_error() {
    assert!(BuilderRequest::from_line(r#"{"id":1,"op":"fresh","root":"/p"}"#).is_err());
    assert!(BuilderRequest::from_line(r#"{"id":1,"op":"sync"}"#).is_err());
    assert!(BuilderRequest::from_line("not json").is_err());
}

#[test]
fn clean_up_queue_reads_and_writes_as_clean_up_queue_with_its_id() {
    let request = BuilderRequest::CleanUpQueue { id: 7 };
    assert_eq!(BuilderRequest::from_line(r#"{"id":7,"op":"cleanUpQueue"}"#).unwrap(), request);
    let written: serde_json::Value = serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(written, serde_json::json!({ "id": 7, "op": "cleanUpQueue" }));
}

#[test]
fn queue_empty_reads_and_writes_as_queue_empty_with_its_id() {
    let request = BuilderRequest::QueueEmpty { id: 7 };
    assert_eq!(BuilderRequest::from_line(r#"{"id":7,"op":"queueEmpty"}"#).unwrap(), request);
    assert_eq!(serde_json::to_value(request).unwrap(), serde_json::json!({ "id": 7, "op": "queueEmpty" }));
}

#[test]
fn run_maintenance_reads_and_writes_as_run_maintenance_with_its_id() {
    let request = BuilderRequest::RunMaintenance { id: 12 };
    assert_eq!(BuilderRequest::from_line(r#"{"id":12,"op":"runMaintenance"}"#).unwrap(), request);
    let written: serde_json::Value = serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(written, serde_json::json!({ "id": 12, "op": "runMaintenance" }));
}

#[test]
fn queue_place_and_layer_state_read_an_optional_ask_and_write_it_only_when_set() {
    let place = |ask| BuilderRequest::QueuePlace { id: 9, root: "/p".into(), folder: None, ask };
    let state = |ask| BuilderRequest::LayerState { id: 9, root: "/p".into(), folder: None, ask };
    for (line, expected) in [
        (r#"{"id":9,"op":"queuePlace","root":"/p","ask":true}"#, place(true)),
        (r#"{"id":9,"op":"queuePlace","root":"/p","ask":false}"#, place(false)),
        (r#"{"id":9,"op":"queuePlace","root":"/p"}"#, place(false)),
        (r#"{"id":9,"op":"layerState","root":"/p","ask":true}"#, state(true)),
        (r#"{"id":9,"op":"layerState","root":"/p"}"#, state(false)),
    ] {
        assert_eq!(BuilderRequest::from_line(line).unwrap(), expected, "{line}");
    }
    assert!(BuilderRequest::from_line(r#"{"id":9,"op":"queuePlace","root":"/p","ask":"yes"}"#).is_err());
    for (request, written) in [
        (place(true), r#"{"op":"queuePlace","id":9,"root":"/p","ask":true}"#),
        (place(false), r#"{"op":"queuePlace","id":9,"root":"/p"}"#),
        (state(true), r#"{"op":"layerState","id":9,"root":"/p","ask":true}"#),
        (state(false), r#"{"op":"layerState","id":9,"root":"/p"}"#),
    ] {
        assert_eq!(serde_json::to_string(&request).unwrap(), written);
    }
}
