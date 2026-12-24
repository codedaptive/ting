use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use serde_json::json;
use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService};
use ::repo_state::GitVcs;

use crate::builder_catch_up_layer::{EnqueueClock, Fixture};
use crate::builder_service_support::{in_process_with, options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, write};

struct BaseWaitClock {
    armed: AtomicBool,
    entered: mpsc::Sender<()>,
}

impl ::builder::QueueClock for BaseWaitClock {
    fn now_ms(&self) -> u64 {
        if std::thread::current().name().is_some_and(|name| name.starts_with("tessera-builder-Overlay-"))
            && self.armed.swap(false, Ordering::SeqCst)
        {
            let _ = self.entered.send(());
        }
        ::builder::QueueClock::now_ms(&::builder::SystemClock)
    }
}

#[test]
fn zit_layer_waiting_on_an_unfinished_overlay_does_not_queue_a_second_base_open() {
    let f = Fixture::new("sync-base-second-open");
    let root = f.layer.to_str().unwrap();
    let child = f.layer.parent().unwrap().join("child");
    git(&f.layer, &["worktree", "add", "-q", "--detach", child.to_str().unwrap(), "HEAD"]);
    let (messages_tx, messages_rx) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&f.state, messages_tx, jobs.clone());
    let watch_options = opts.watch_options.clone();
    opts.watch_options = Arc::new(move || {
        let mut options = watch_options();
        options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
        options
    });
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let release_rx = Mutex::new(release_rx);
    let forward = opts.job_log.clone();
    let start = format!(" job start sync {root}");
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            let _ = started_tx.send(());
            let _ = release_rx.lock().unwrap().recv();
        }
    });
    let (checked_tx, checked_rx) = mpsc::channel();
    let clock = Arc::new(BaseWaitClock { armed: AtomicBool::new(false), entered: checked_tx });
    opts.clock = clock.clone();
    let service = Arc::new(BuilderService::start(opts).unwrap());
    let request = |value: serde_json::Value| BuilderRequest::from_line(&value.to_string()).unwrap();
    let reply = |id| loop {
        let line = messages_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        if value["id"] == id { break value; }
    };
    service.handle(request(json!({"id": 1, "op": "ensure", "projectPath": root})));
    assert_eq!(reply(1)["result"]["kind"], "ready");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    service.handle(request(json!({"id": 5, "op": "caughtUp", "root": root})));
    assert_eq!(reply(5)["ok"], true);
    let before = jobs.all().len();
    let waiting = service.clone();
    let sync = request(json!({"id": 2, "op": "sync", "root": root}));
    let waiter = std::thread::spawn(move || waiting.handle(sync));
    started_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
    service.handle(request(json!({"id": 3, "op": "catchUpStart", "root": root})));
    assert_eq!(reply(3)["ok"], true);
    f.mark_unfinished();
    register_project_over(&f.state, &child, &RegisterOptions {
        base: Some(root.into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &GitVcs::default()).unwrap();
    clock.armed.store(true, Ordering::SeqCst);
    service.handle(request(json!({"id": 4, "op": "ensure", "projectPath": child})));
    assert_eq!(reply(4)["result"]["kind"], "building");
    checked_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let queued = service.queue_state();
    write(&f.layer, "later.rs", "pub fn later() {}\n");
    release_tx.send(()).unwrap();
    waiter.join().unwrap();
    let synced = reply(2);
    assert!(queued.waiting.iter().any(|job| job.kind == ::builder::JobKind::CatchUp && job.root == root), "{queued:?}");
    assert!(!queued.waiting.iter().any(|job| job.kind == ::builder::JobKind::Open && job.root == root), "{queued:?}");
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end catch-up {root} ok")))), "{:?}", jobs.all());
    assert!(jobs.wait_ended_ok("open", child.to_str().unwrap()), "{:?}", jobs.all());
    service.stop(EVENT_HANG_GUARD);
    assert!(!jobs.all()[before..].iter().any(|line| line.ends_with(&format!(" job start open {root}"))), "{:?}", jobs.all());
    assert_eq!(synced["ok"], true, "{synced}");
    assert_eq!(synced["result"]["sync"]["added"], json!(["later.rs"]), "{synced}");
}

#[test]
fn zit_sync_queued_before_a_second_open_answers_its_own_result() {
    let reply = sync_on_replaced_hold("sync");
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["filesChanged"], 1, "{reply}");
    assert_eq!(reply["result"]["sync"]["added"], json!(["later.rs"]), "{reply}");
}

#[test]
fn zit_sync_paths_queued_before_a_second_open_answers_its_own_result() {
    let reply = sync_on_replaced_hold("syncPaths");
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["changed"], 1, "{reply}");
    assert!(!reply.to_string().contains("was released by the index builder"), "{reply}");
}

fn sync_on_replaced_hold(op: &'static str) -> serde_json::Value {
    let f = Fixture::new("sync-replaced-hold");
    let job_kind = if op == "syncPaths" { "watch-sync" } else { "sync" };
    let root = f.layer.to_str().unwrap();
    let (open_started_tx, open_started_rx) = mpsc::channel();
    let (open_release_tx, open_release_rx) = mpsc::channel::<()>();
    let open_release_rx = Mutex::new(open_release_rx);
    let (sync_started_tx, sync_started_rx) = mpsc::channel();
    let (sync_release_tx, sync_release_rx) = mpsc::channel::<()>();
    let sync_release_rx = Mutex::new(sync_release_rx);
    let (enqueued_tx, enqueued_rx) = mpsc::channel();
    let clock = Arc::new(EnqueueClock { armed: AtomicBool::new(false), entered: enqueued_tx, waiter: "tessera-builder-request" });
    let open_armed = Arc::new(AtomicBool::new(false));
    let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
        options.clock = clock.clone();
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        let forward = options.job_log.clone();
        let open_armed = open_armed.clone();
        let open_start = format!(" job start open {root}");
        let sync_start = format!(" job start {job_kind} {root}");
        options.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&open_start) && open_armed.swap(false, Ordering::SeqCst) {
                let _ = open_started_tx.send(());
                let _ = open_release_rx.lock().unwrap().recv();
            } else if line.ends_with(&sync_start) {
                let _ = sync_started_tx.send(());
                let _ = sync_release_rx.lock().unwrap().recv();
            }
        });
    });
    let ensured = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    assert_eq!(wire.request("caughtUp", json!({"root": root}))["ok"], true);
    f.mark();
    let before = jobs.all().len();
    open_armed.store(true, Ordering::SeqCst);
    let building = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(building["result"]["kind"], "building", "{building}");
    open_started_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
    clock.armed.store(true, Ordering::SeqCst);
    let request_root = root.to_owned();
    let waiter = std::thread::spawn(move || {
        let reply = wire.request(op, json!({"root": request_root, "paths": ["later.rs"]}));
        (reply, wire)
    });
    enqueued_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
    open_release_tx.send(()).unwrap();
    sync_started_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
    write(&f.layer, "later.rs", "pub fn later() {}\n");
    sync_release_tx.send(()).unwrap();
    let (reply, mut wire) = waiter.join().unwrap();
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end open {root} ok")))), "{:?}", jobs.all());
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end {job_kind} {root} ok")))), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
    reply
}
