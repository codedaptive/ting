// codechi:test zit

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};

use ::builder::registry::{project_layer_of, register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService, JobKind};
use serde_json::Value;

use crate::builder_per_repo_runners::hold_cold_builds;
use crate::builder_process_support::{wait_for, wait_until};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};

fn fixture(name: &str, indexed: bool, stack: bool) -> (TempTree, PathBuf, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let base = tree.root.join("base");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = fs::canonicalize(base).unwrap();
    let state = tree.root.join("state");
    let vcs = ::repo_state::GitVcs::default();
    if indexed {
        let store = ::store::Store::open_writer(&::store::location::database_path(&base)).unwrap();
        let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
        assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
    }
    let overlay = |name: &str, parent: &Path| {
        let layer = tree.root.join(name);
        git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        let layer = fs::canonicalize(layer).unwrap();
        register_project_over(&state, &layer, &RegisterOptions {
            base: Some(parent.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
        layer
    };
    let first = overlay("layer1", &base);
    let layer = if stack { overlay("layer2", &first) } else { first };
    (tree, state, base, layer)
}

fn reply(service: &BuilderService, messages: &mpsc::Receiver<String>, req: BuilderRequest) -> Value {
    service.handle(req);
    loop {
        let value: Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if value["id"] == 1 {
            return value;
        }
    }
}

fn request(service: &BuilderService, messages: &mpsc::Receiver<String>, req: BuilderRequest) -> Value {
    let value = reply(service, messages, req);
    assert_eq!(value["ok"], true, "{value}");
    value["result"].clone()
}

fn ensure(root: &str) -> BuilderRequest {
    BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None }
}

fn layer_state(root: &str) -> BuilderRequest {
    BuilderRequest::LayerState { id: 1, root: root.into(), folder: None, ask: false }
}

fn queued_gone_base(stack: bool) {
    let (tree, state, base, layer) = fixture("queued-gone-base", true, stack);
    let root = layer.to_str().unwrap();
    let gone = base.to_str().unwrap();
    let moved = tree.root.join("base-away");
    fs::rename(&base, &moved).unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    opts.env = Arc::new(|_| None);
    let service = BuilderService::start(opts).unwrap();
    let failed_line = format!(" job end open {root} failed: {gone} is gone");
    let gone_job = |line: &str| ["cold-build", "seed", "catch-up", "sync", "open"].iter().any(|kind|
        line.contains(&format!(" job start {kind} {gone}")) || line.contains(&format!(" job end {kind} {gone} ")));
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&failed_line) || gone_job(line))), "{:?}", jobs.all());
    assert!(jobs.all().iter().any(|line| line.ends_with(&failed_line)), "{:?}", jobs.all());
    assert!(!jobs.all().iter().any(|line| gone_job(line)), "{:?}", jobs.all());
    assert!(!base.exists(), "gone base was recreated after open failure");
    assert!(wait_until(|| request(&service, &messages, layer_state(root))["state"] == "failed"));
    let status = request(&service, &messages, layer_state(root));
    assert_eq!(status["message"], format!("{gone} is gone"));
    let starts = |lines: &[String]| lines.iter().filter(|line| {
        line.contains(" job start ") && (line.ends_with(root) || line.ends_with(gone))
    }).count();
    let open_starts = |lines: &[String]| lines.iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count();
    let database = ::store::location::database_path(&layer);
    let cases = [
        ("Ensure", ensure(root), Some(serde_json::json!({"kind": "failed", "message": format!("{gone} is gone")}))),
        ("Index", BuilderRequest::Index { id: 1, root: root.into(), folder: None, quiet: false }, None),
        ("Init", BuilderRequest::Init { id: 1, root: root.into(), folder: None }, None),
        ("CatchUpLayer", BuilderRequest::CatchUpLayer { id: 1, root: root.into(), timeout_ms: 1000, folder: None }, None),
        ("CatchUpStart", BuilderRequest::CatchUpStart { id: 1, root: root.into(), folder: None }, None),
        ("Sync", BuilderRequest::Sync { id: 1, root: root.into(), folder: None }, None),
        ("SyncPaths", BuilderRequest::SyncPaths { id: 1, root: root.into(), paths: vec!["file.rs".into()], folder: None }, None),
        ("SessionStart", BuilderRequest::SessionStart { id: 1, project_path: root.into(), folder: None }, Some(serde_json::json!({"kind": "nothing"}))),
    ];
    for (name, call, expected) in cases {
        let before = jobs.all();
        let database_existed = database.exists();
        let answer = reply(&service, &messages, call);
        if let Some(expected) = expected {
            assert_eq!(answer["ok"], true, "{name}: {answer}");
            assert_eq!(answer["result"], expected, "{name}: {answer}");
        } else {
            assert_eq!(answer["ok"], false, "{name}: {answer}");
            assert!(answer["error"].as_str().is_some_and(|error| error.contains(&format!("{gone} is gone"))), "{name}: {answer}");
        }
        request(&service, &messages, layer_state(root));
        let after = jobs.all();
        assert_eq!(open_starts(&after), open_starts(&before), "{name}: {after:?}");
        assert_eq!(starts(&after), starts(&before), "{name}: {after:?}");
        let queue = service.queue_state();
        assert!(!queue.waiting.iter().chain(&queue.running).any(|job| job.root == root || job.root == gone), "{name}: {queue:?}");
        let after_queue = jobs.all();
        assert_eq!(starts(&after_queue), starts(&before), "{name}: {after_queue:?}");
        assert!(!base.exists(), "{name}: gone base was recreated");
        assert_eq!(database.exists(), database_existed, "{name}: layer database existence changed");
    }
    assert!(!jobs.all().iter().any(|line| gone_job(line)), "{:?}", jobs.all());
    assert_eq!(project_layer_of(&state, &layer).unwrap().kind, ProjectKind::Overlay);
    assert!(layer.is_dir());
    fs::rename(&moved, &base).unwrap();
    assert_eq!(request(&service, &messages, ensure(root))["kind"], "building");
    assert!(jobs.wait_ended_ok("open", root), "{:?}", jobs.all());
    assert!(wait_until(|| request(&service, &messages, layer_state(root))["state"] == "built"));
    service.stop(EVENT_HANG_GUARD);
}

macro_rules! queued_cases {
    ($($name:ident: $stack:expr),+ $(,)?) => {
        $(#[test] fn $name() { queued_gone_base($stack); })+
    };
}

queued_cases! {
    zit_queued_direct_gone_base: false,
    zit_queued_deeper_gone_base: true,
}

#[test]
fn zit_waiting_layer_fails_when_base_disappears() {
    let (tree, state, base, layer) = fixture("waiting-gone-base", false, false);
    let root = layer.to_str().unwrap();
    let gone = base.to_str().unwrap();
    let moved = tree.root.join("base-away");
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    opts.env = Arc::new(|_| None);
    let (starts, releases) = hold_cold_builds(&mut opts, &[gone.to_owned()]);
    let service = BuilderService::start(opts).unwrap();
    assert_eq!(request(&service, &messages, ensure(root))["kind"], "building");
    assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 0);
    let waiting = wait_until(|| service.queue_state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == root));
    if !waiting {
        releases[0].send(()).unwrap();
    }
    assert!(waiting, "layer open did not wait: {:?}", service.queue_state());
    fs::rename(&base, &moved).unwrap();
    releases[0].send(()).unwrap();
    let failed_line = format!(" job end open {root} failed: {gone} is gone");
    assert!(wait_for(|| jobs.all().iter().any(|line| line.ends_with(&failed_line))), "{:?}", jobs.all());
    assert!(!base.exists(), "gone base was recreated after open failure");
    let queue = service.queue_state();
    assert!(!queue.waiting.iter().any(|job| job.kind == JobKind::Open && job.root == root), "{queue:?}");
    assert_eq!(request(&service, &messages, layer_state(root))["state"], "failed");
    service.stop(EVENT_HANG_GUARD);
}
