// codechi:test zit

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService, JobKind};
use ::repo_state::GitVcs;
use ::store::{location::database_path, schema::STORE_KIT_ID, LayeredStore, Store, StoreError};

use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

struct ReleaseGate(PathBuf);

impl Drop for ReleaseGate {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.0, "");
    }
}

fn reply(messages: &Receiver<String>, id: u64) -> serde_json::Value {
    loop {
        let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap();
        if value["id"] == id { return value; }
    }
}

#[test]
fn zit_old_format_layer_index_at_start() {
    let tree = temp_tree("old-format-layer-index-at-start");
    let base = tree.root.join("base");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    let base = std::fs::canonicalize(base).unwrap();
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();

    let layers = ["missing", "old_a", "old_b"].map(|name| {
        let layer = tree.root.join(name);
        git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        let layer = std::fs::canonicalize(layer).unwrap();
        register_project_over(&state, &layer, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
        if name != "missing" {
            let db = database_path(&layer);
            drop(LayeredStore::create(&db, Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
            let connection = rusqlite::Connection::open(&db).unwrap();
            assert_eq!(connection.execute(
                "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
                rusqlite::params![10, STORE_KIT_ID],
            ).unwrap(), 1);
        }
        layer
    });

    let gate = tree.root.join("gate");
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    let gate_name = gate.to_str().unwrap().to_owned();
    opts.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE").then(|| gate_name.clone()));
    let _release = ReleaseGate(gate.clone());
    let service = BuilderService::start(opts).unwrap();
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| layers.iter().any(|root|
        line.ends_with(&format!(" job start open {}", root.display()))))), "{:?}", jobs.all());
    let started = jobs.all();
    let target = if started.iter().any(|line| line.ends_with(&format!(" job start open {}", layers[1].display()))) {
        &layers[2]
    } else {
        &layers[1]
    };
    let root = target.to_str().unwrap().to_owned();
    let answer = std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        let request_root = root.clone();
        let service_ref = &service;
        let handle = scope.spawn(move || service_ref.handle(BuilderRequest::Index {
            id: 1, root: request_root, folder: None, quiet: true,
        }));
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        let early = loop {
            if service.queue_state().waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == root) {
                break None;
            }
            assert!(Instant::now() < deadline, "index neither replied nor queued a cold build: {:?}", service.queue_state());
            match messages.recv_timeout(Duration::from_millis(20)) {
                Ok(line) => {
                    let value: serde_json::Value = serde_json::from_str(&line).unwrap();
                    if value["id"] == 1 { break Some(value); }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(error) => panic!("message channel closed: {error}"),
            }
        };
        std::fs::write(&gate, "").unwrap();
        handle.join().unwrap();
        early.unwrap_or_else(|| reply(&messages, 1))
    });
    service.stop(LIMIT);
    assert_eq!(answer["ok"], true, "rules 40 and 56: index must rebuild the old-format layer: {answer}");
    let error = Store::open_reader(&database_path(target)).err();
    assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "rule 56: {error:?}");
}
