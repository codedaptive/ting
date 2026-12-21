// codechi:test zit

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use ::builder::BuilderService;
use serde_json::{json, Value};
use store::{location::database_path, Store};

use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

const PLACE_OP: &str = "queuePlace";

struct Release(Option<mpsc::Sender<()>>);

impl Drop for Release {
    fn drop(&mut self) {
        if let Some(sender) = self.0.take() {
            let _ = sender.send(());
        }
    }
}

struct Wire {
    requests: mpsc::Sender<String>,
    replies: mpsc::Receiver<String>,
    next_id: u64,
}

impl Wire {
    fn send(&mut self, op: &str, fields: Value) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        let mut message = json!({"id": id, "op": op});
        message.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        self.requests.send(format!("{message}\n")).unwrap();
        id
    }

    fn reply(&self, id: u64) -> Value {
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        loop {
            let line = self.replies.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
            let message: Value = serde_json::from_str(&line).unwrap();
            if message["id"] == id {
                assert_eq!(message["ok"], true, "{message}");
                return message;
            }
        }
    }

    fn request(&mut self, op: &str, fields: Value) -> Value {
        let id = self.send(op, fields);
        self.reply(id)
    }
}

fn place(wire: &mut Wire, root: &str) -> Value {
    wire.request(PLACE_OP, json!({"root": root}))["result"].clone()
}

#[test]
fn zit_sync_job_place() {
    let cases: Vec<_> = ["running-catch-up", "running-watch-sync", "running-sync", "queued-catch-up"]
        .into_iter()
        .map(|name| (name, std::thread::spawn(move || {
            let tree = temp_tree(&format!("sync-place-{name}"));
            let source = tree.root.join("source");
            std::fs::create_dir(&source).unwrap();
            git(&source, &["init", "-q"]);
            write(&source, "first.rs", "pub fn first() {}\n");
            git(&source, &["add", "."]);
            git(&source, &["commit", "-q", "-m", "fixture"]);
            let count = if name == "queued-catch-up" { 3 } else { 1 };
            let mut roots = vec![source];
            for n in 1..count {
                let path = tree.root.join(format!("worktree-{n}"));
                git(&roots[0], &["worktree", "add", "-q", "--detach", path.to_str().unwrap()]);
                roots.push(path);
            }
            let vcs = ::repo_state::GitVcs::default();
            let index_options = ::index::IndexOptions { git: Some(&vcs), threads: 1, files_per_batch: 1, resolve: false, ..Default::default() };
            for root in &roots {
                assert!(::index::build_project_index(root, &database_path(root), &index_options, Duration::ZERO, &mut |_| {}, None).unwrap().success);
            }
            if name == "running-catch-up" {
                let store = Store::open_writer(&database_path(&roots[0])).unwrap();
                store.set_metadata(::index::INDEX_STATE_KEY, "indexing", 1).unwrap();
                store.begin_index_job(1).unwrap();
                store.close().unwrap();
            }
            let roots: Vec<_> = roots.into_iter().map(|p| p.to_str().unwrap().to_string()).collect();
            let kind = match name {
                "running-watch-sync" => "watch-sync",
                "running-sync" => "sync",
                _ => "catch-up",
            };
            let (sent, replies) = mpsc::channel();
            let jobs = Arc::new(JobLines::default());
            let mut opts = options(&tree.root.join("state"), sent, jobs.clone());
            opts.env = Arc::new(|_| None);
            let (started_tx, started_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel::<()>();
            let release_rx = Mutex::new(release_rx);
            let armed = Arc::new(AtomicBool::new(name == "running-catch-up"));
            let gate = armed.clone();
            let log = opts.job_log.clone();
            opts.job_log = Arc::new(move |line| {
                log(line);
                if line.contains(&format!(" job start {kind} ")) && gate.swap(false, Ordering::SeqCst) {
                    let _ = started_tx.send(());
                    let _ = release_rx.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
                }
            });
            let service = Arc::new(BuilderService::start(opts).unwrap());
            let (requests, inbox) = mpsc::channel();
            let (finished, stopped) = mpsc::channel();
            let serving_service = service.clone();
            let serving = std::thread::spawn(move || {
                serving_service.serve(inbox);
                let _ = finished.send(());
            });
            let mut wire = Wire { requests, replies, next_id: 0 };
            let mut release = Release(Some(release_tx));
            for root in &roots {
                assert_eq!(wire.request("ensure", json!({"projectPath": root}))["result"], json!({"kind": "ready", "root": root}));
                if name != "running-catch-up" {
                    wire.request("caughtUp", json!({"root": root}));
                }
            }
            if name != "running-catch-up" {
                armed.store(true, Ordering::SeqCst);
                match name {
                    "running-watch-sync" => { wire.send("syncPaths", json!({"root": roots[0], "paths": ["first.rs"]})); }
                    "running-sync" => { wire.send("sync", json!({"root": roots[0]})); }
                    _ => { wire.request("catchUpStart", json!({"root": roots[0]})); }
                }
            }
            assert!(started_rx.recv_timeout(EVENT_HANG_GUARD).is_ok(), "{name}: {:?}", jobs.all());
            if name == "queued-catch-up" {
                for root in &roots[1..] {
                    wire.request("catchUpStart", json!({"root": root}));
                }
            }
            let target = if name == "queued-catch-up" { &roots[2] } else { &roots[0] };
            let actual = place(&mut wire, target);
            let before = jobs.all();
            release.0.take().unwrap().send(()).unwrap();
            for root in &roots {
                let end = format!(" job end {kind} {root} ok");
                let previous = before.iter().filter(|line| line.ends_with(&end)).count();
                assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&end)).count() > previous), "{name}: {:?}", jobs.all());
            }
            drop(wire);
            assert!(stopped.recv_timeout(EVENT_HANG_GUARD).is_ok(), "{name}: serving did not stop");
            serving.join().unwrap();
            service.stop(EVENT_HANG_GUARD);
            if name == "queued-catch-up" {
                assert_eq!(actual, json!({"place":"queued","jobsAhead":1,"coldBuildsAhead":0}), "{name}");
            } else {
                assert_eq!(actual, json!({"place":"running"}), "{name}");
            }
        })))
        .collect();
    let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
