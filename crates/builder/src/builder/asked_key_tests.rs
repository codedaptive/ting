// codechi:test zut
use super::asked_key::asked_key;
use super::hold_key::HoldKey;
use super::BuilderRequest;
use crate::registry::ProjectKind;

fn key(root: &str, folder: Option<&str>) -> HoldKey {
    HoldKey { root: root.into(), folder: folder.map(str::to_string) }
}

#[test]
fn only_calls_that_wait_or_answer_for_a_job_ask_for_it() {
    let root = || "/w".to_string();
    let alt = || Some("alt".to_string());
    for (request, expected) in [
        (BuilderRequest::Ensure { id: 1, project_path: "/w/src".into(), anchor_root: None, folder: alt() }, Some(key("near:/w/src", Some("alt")))),
        (BuilderRequest::Sync { id: 1, root: root(), folder: None }, Some(key("/w", None))),
        (BuilderRequest::CheckFreshness { id: 1, root: root(), folder: alt() }, Some(key("/w", Some("alt")))),
        (BuilderRequest::SyncPaths { id: 1, root: root(), paths: vec![], folder: None }, Some(key("/w", None))),
        (BuilderRequest::CatchUpLayer { id: 1, root: root(), timeout_ms: 1, folder: alt() }, Some(key("/w", Some("alt")))),
        (BuilderRequest::Init { id: 1, root: root(), folder: None }, Some(key("/w", None))),
        (BuilderRequest::Index { id: 1, root: root(), folder: None, quiet: false }, Some(key("/w", None))),
        (BuilderRequest::QueuePlace { id: 1, root: root(), folder: None, ask: false }, None),
        (BuilderRequest::LayerState { id: 1, root: root(), folder: None, ask: false }, None),
        (BuilderRequest::QueuePlace { id: 1, root: root(), folder: alt(), ask: true }, Some(key("/w", Some("alt")))),
        (BuilderRequest::LayerState { id: 1, root: root(), folder: None, ask: true }, Some(key("/w", None))),
        (BuilderRequest::Register { id: 1, root: root(), base: "/b".into(), kind: ProjectKind::Overlay, folder: None }, None),
        (BuilderRequest::SessionStart { id: 1, project_path: root(), folder: None }, None),
        (BuilderRequest::CatchUpStart { id: 1, root: root(), folder: None }, None),
        (BuilderRequest::QueueEmpty { id: 1 }, None),
    ] {
        let found = asked_key(&request, key, |path, folder| key(&format!("near:{path}"), folder));
        assert_eq!(found, expected, "{request:?}");
    }
}
