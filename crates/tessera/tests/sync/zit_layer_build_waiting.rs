// codechi:test zit
use std::fs;
use std::process::{Child, Command};
use std::sync::{mpsc, Arc};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService};
use ::store::{location::database_path, Store};
use serde_json::{json, Value};

use crate::builder_process_support::wait_until;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

struct ForeignProcess(Child);

impl Drop for ForeignProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn request(service: &BuilderService, messages: &mpsc::Receiver<String>, req: BuilderRequest) -> Value {
    service.handle(req);
    loop {
        let value: Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if value["id"] == 1 {
            assert_eq!(value["ok"], true, "{value}");
            return value["result"].clone();
        }
    }
}

#[test]
fn zit_layer_build_waiting() {
    let mut failed = Vec::new();
    for (name, lock_name) in [("foreign writer", "writer.pid"), ("foreign rebuild", "rebuild.pid")] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree("layer-build-waiting");
            let base = tree.root.join("base");
            let layer = tree.root.join("layer");
            let state = tree.root.join("state");
            write(&base, "a.rs", "pub fn fixture() {}\n");
            git(&base, &["init", "-q"]);
            git(&base, &["add", "."]);
            git(&base, &["commit", "-q", "-m", "fixture"]);
            let base = fs::canonicalize(base).unwrap();
            let vcs = ::repo_state::GitVcs::default();
            let store = Store::open_writer(&database_path(&base)).unwrap();
            let index_options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
            assert!(::index::index_repo(&base, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
            store.close().unwrap();
            git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
            register_project_over(&state, &layer, &RegisterOptions {
                base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
            }, &vcs).unwrap();
            let layer = fs::canonicalize(layer).unwrap();
            let root = layer.to_str().unwrap().to_owned();
            let folder = database_path(&layer).parent().unwrap().to_path_buf();
            fs::create_dir_all(&folder).unwrap();
            let foreign = ForeignProcess(Command::new("sleep").arg("600").spawn().unwrap());
            let lock_path = folder.join(lock_name);
            fs::write(&lock_path, format!(r#"{{"pid":{},"mode":"rebuild"}}"#, foreign.0.id())).unwrap();
            let message = if lock_name == "writer.pid" {
                let holder: ::host_lock::writer::WriterLockInfo = serde_json::from_slice(&fs::read(&lock_path).unwrap()).unwrap();
                ::host_lock::writer::writer_lock_held_message(Some(&holder), &lock_path)
            } else {
                format!("a rebuild of {root} is under way")
            };
            let (send, messages) = mpsc::channel();
            let jobs = Arc::new(JobLines::default());
            let mut opts = options(&state, send, jobs.clone());
            opts.env = Arc::new(|_| None);
            let service = BuilderService::start(opts).unwrap();
            let call = |req| request(&service, &messages, req);
            let status = || call(BuilderRequest::LayerState { id: 1, root: root.clone(), folder: None, ask: false });
            assert_eq!(call(BuilderRequest::Ensure { id: 1, project_path: root.clone(), anchor_root: None, folder: None })["kind"], "building");
            assert!(jobs.wait_ended_ok("open", &root), "{name}: {:?}", jobs.all());
            assert!(wait_until(|| service.queue_state().running.is_empty()));
            let waiting = status();
            let before = jobs.all().iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count();
            fs::remove_file(&lock_path).unwrap();
            drop(foreign);
            assert!(wait_until(|| status()["state"] == "built"), "{name}: {:?}", jobs.all());
            let after = jobs.all().iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count();
            service.stop(EVENT_HANG_GUARD);
            assert_eq!(after, before + 1, "{name}: reopen count");
            assert_eq!(waiting, json!({"state": "waiting", "message": message}), "{name}");
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
