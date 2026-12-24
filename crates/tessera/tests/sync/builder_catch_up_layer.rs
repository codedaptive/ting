// codechi:test rit
//! Catch-up requests against held overlay layers, through the client and the service wire.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{read_layer_currency, CatchUpOutcome, EnsureOutcome};
use ::index::overlay::{build_overlay, OverlayCurrency, OVERLAY_BUILD_KEY};
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{GitVcs, Revision};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{LayeredStore, Store};
use serde_json::json;

use crate::builder_process_support::{client_options, BUILDER_NO_WATCH};
use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

pub(crate) struct Fixture {
    tree: TempTree,
    pub(crate) state: PathBuf,
    pub(crate) layer: PathBuf,
    base: Store,
}

impl Fixture {
    pub(crate) fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let base_root = tree.root.join("base");
        write(&base_root, "a.rs", "pub fn a() {}\n");
        git(&base_root, &["init", "-q"]);
        write(&base_root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
        git(&base_root, &["add", "."]);
        git(&base_root, &["commit", "-q", "-m", "base"]);
        let commit = git(&base_root, &["rev-parse", "HEAD"]);
        let vcs = GitVcs::default();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, resolve: false, git: Some(&vcs), ..IndexOptions::default() };
        let base = Store::open_writer(&database_path(&base_root)).unwrap();
        assert!(index_repo(&base_root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let layer = tree.root.join("worktree");
        git(&base_root, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        let state = tree.root.join("state");
        register_project_over(&state, &layer, &RegisterOptions {
            base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..RegisterOptions::default()
        }, &vcs).unwrap();
        let reader = Box::new(Store::open_reader(base.path()).unwrap());
        let overlay = LayeredStore::create(&database_path(&layer), reader).unwrap();
        let (_, result) = build_overlay(overlay, base.content_revision().unwrap(), &vcs, &layer,
            &Revision(commit), &options, &mut |_| {}, None).unwrap();
        assert!(result.success);
        Self { tree, state, layer, base }
    }

    pub(crate) fn mark(&self) {
        let reader = Box::new(Store::open_reader(self.base.path()).unwrap());
        let layer = LayeredStore::open(&database_path(&self.layer), reader).unwrap().into_store();
        layer.set_metadata(OVERLAY_BUILD_KEY, "1", 1_000).unwrap();
        drop(layer);
        assert_eq!(read_layer_currency(&self.state, &self.layer).unwrap(), Some(OverlayCurrency::Marked));
    }

    pub(crate) fn mark_unfinished(&self) {
        let reader = Box::new(Store::open_reader(self.base.path()).unwrap());
        let layer = LayeredStore::open(&database_path(&self.layer), reader).unwrap().into_store();
        layer.set_metadata(::store::schema::WRITE_COUNT_KEY, "0", 1_000).unwrap();
    }
}

#[test]
fn zit_catch_up_layer_answers_caught_up_on_a_held_layer_and_leaves_it_current() {
    let f = Fixture::new("catch-up-layer-client");
    let mut options = client_options(&f.state, Duration::from_secs(20));
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    let root = f.layer.to_str().unwrap();
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
    client.caught_up(root);
    f.mark();
    assert!(matches!(client.catch_up_layer(root, EVENT_HANG_GUARD), Ok(CatchUpOutcome::CaughtUp)));
    assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
}

#[test]
fn zit_catch_up_layer_times_out_behind_a_running_job_and_a_later_call_answers_caught_up() {
    let f = Fixture::new("catch-up-layer-wire");
    let cold = f.tree.root.join("cold");
    write(&cold, "b.rs", "pub fn b() {}\n");
    git(&cold, &["init", "-q"]);
    git(&cold, &["add", "."]);
    git(&cold, &["commit", "-q", "-m", "cold"]);
    let root = f.layer.to_str().unwrap();
    let cold_root = cold.to_str().unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let mut release_tx = None;
    let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
        let (sender, receiver) = mpsc::channel::<()>();
        release_tx = Some(sender);
        let release_rx = Mutex::new(receiver);
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        options.env = Arc::new(move |name| {
            if name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS" {
                let _ = entered_tx.send(());
                let _ = release_rx.lock().unwrap().recv();
                None
            } else {
                std::env::var(name).ok()
            }
        });
    });
    // The sender drops before the serving guard, including on unwind.
    let release_tx = release_tx.unwrap();
    let not_held = wire.request("catchUpLayer", json!({"root": cold_root, "timeoutMs": 50}));
    assert_eq!(not_held["ok"], false, "{not_held}");
    assert_eq!(not_held["errorName"], "NotHeldError", "{not_held}");
    let ensured = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    f.mark();
    let end = format!(" job end catch-up {root} ok");
    let previous_ends = jobs.all().iter().filter(|line| line.ends_with(&end)).count();
    let building = wire.request("ensure", json!({"projectPath": cold_root}));
    assert_eq!(building["result"]["kind"], "building", "{building}");
    entered_rx.recv_timeout(EVENT_HANG_GUARD).expect("cold build entered the gate");
    let timed_out = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 50}));
    assert_eq!(timed_out["ok"], true, "{timed_out}");
    assert_eq!(timed_out["result"], json!({"kind": "timedOut"}), "{timed_out}");
    drop(release_tx);
    assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&end)).count() > previous_ends), "{:?}", jobs.all());
    let caught_up = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 600_000}));
    assert_eq!(caught_up["ok"], true, "{caught_up}");
    assert_eq!(caught_up["result"], json!({"kind": "caughtUp"}), "{caught_up}");
    assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
    wire.close();
    serving.join().unwrap();
}

pub(crate) struct EnqueueClock {
    pub(crate) armed: AtomicBool,
    pub(crate) entered: mpsc::Sender<()>,
    pub(crate) waiter: &'static str,
}
impl ::builder::QueueClock for EnqueueClock {
    fn now_ms(&self) -> u64 {
        let on_the_waiter = std::thread::current().name() == Some(self.waiter);
        if on_the_waiter && self.armed.swap(false, Ordering::SeqCst) {
            let _ = self.entered.send(());
        }
        ::builder::QueueClock::now_ms(&::builder::SystemClock)
    }
}

#[test]
fn zit_catch_up_layer_follows_its_replaced_hold_to_its_own_outcome() {
    let f = Fixture::new("catch-up-layer-replaced");
    let root = f.layer.to_str().unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let release_rx = Mutex::new(release_rx);
    let (enqueued_tx, enqueued_rx) = mpsc::channel();
    let clock = Arc::new(EnqueueClock { armed: AtomicBool::new(false), entered: enqueued_tx, waiter: "tessera-builder-request" });
    let armed = Arc::new(AtomicBool::new(false));
    let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
        options.clock = clock.clone();
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        let forward = options.job_log.clone();
        let armed = armed.clone();
        let start = format!(" job start open {root}");
        options.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&start) && armed.swap(false, Ordering::SeqCst) {
                let _ = entered_tx.send(());
                let _ = release_rx.lock().unwrap().recv();
            }
        });
    });
    let ensured = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    assert_eq!(wire.request("caughtUp", json!({"root": root}))["ok"], true);
    f.mark();
    let before = jobs.all().len();
    armed.store(true, Ordering::SeqCst);
    let building = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(building["result"]["kind"], "building", "{building}");
    entered_rx.recv_timeout(EVENT_HANG_GUARD).expect("replacement open entered the gate");
    clock.armed.store(true, Ordering::SeqCst);
    let request_root = root.to_string();
    let waiter = std::thread::spawn(move || {
        let reply = wire.request("catchUpLayer", json!({"root": request_root, "timeoutMs": 600_000}));
        (reply, wire)
    });
    enqueued_rx.recv_timeout(EVENT_HANG_GUARD).expect("catch-up entered the queue");
    release_tx.send(()).unwrap();
    let (reply, mut wire) = waiter.join().unwrap();
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"], json!({"kind": "caughtUp"}), "{reply}");
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end open {root} ok")))), "{:?}", jobs.all());
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end catch-up {root} ok")))), "{:?}", jobs.all());
    assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_catch_up_layer_fails_when_the_service_stops_while_it_waits() {
    let f = Fixture::new("catch-up-layer-stop");
    let cold = f.tree.root.join("cold");
    write(&cold, "b.rs", "pub fn b() {}\n");
    git(&cold, &["init", "-q"]);
    git(&cold, &["add", "."]);
    git(&cold, &["commit", "-q", "-m", "cold"]);
    let root = f.layer.to_str().unwrap();
    let (messages, replies) = mpsc::channel();
    let jobs = Arc::new(crate::builder_service_support::JobLines::default());
    let mut options = crate::builder_service_support::options(&f.state, messages, jobs.clone());
    let watch_options = options.watch_options.clone();
    options.watch_options = Arc::new(move || {
        let mut options = watch_options();
        options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
        options
    });
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_sender, release_rx) = mpsc::channel::<()>();
    let release_rx = Mutex::new(release_rx);
    options.env = Arc::new(move |name| {
        if name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS" {
            let _ = entered_tx.send(());
            let _ = release_rx.lock().unwrap().recv();
            None
        } else {
            std::env::var(name).ok()
        }
    });
    let (enqueued_tx, enqueued_rx) = mpsc::channel();
    let clock = Arc::new(EnqueueClock { armed: AtomicBool::new(false), entered: enqueued_tx, waiter: "catch-up-waiter" });
    options.clock = clock.clone();
    let service = Arc::new(::builder::BuilderService::start(options).unwrap());
    let release_gate = release_sender;
    let request = |value: serde_json::Value| ::builder::BuilderRequest::from_line(&value.to_string()).unwrap();
    service.handle(request(json!({"id": 1, "op": "ensure", "projectPath": root})));
    let ensured = loop {
        let line = replies.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let message: serde_json::Value = serde_json::from_str(&line).unwrap();
        if message["id"] == 1 { break message; }
    };
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    f.mark();
    service.handle(request(json!({"id": 2, "op": "ensure", "projectPath": cold})));
    entered_rx.recv_timeout(EVENT_HANG_GUARD).expect("cold build entered the gate");
    clock.armed.store(true, Ordering::SeqCst);
    let waiting_service = service.clone();
    let catch_up = request(json!({"id": 3, "op": "catchUpLayer", "root": root, "timeoutMs": 600_000}));
    let waiter = std::thread::Builder::new().name("catch-up-waiter".into())
        .spawn(move || waiting_service.handle(catch_up)).unwrap();
    enqueued_rx.recv_timeout(EVENT_HANG_GUARD).expect("catch-up entered the queue");
    let stopping_service = service.clone();
    let stopping = std::thread::spawn(move || stopping_service.stop(EVENT_HANG_GUARD));
    waiter.join().unwrap();
    drop(release_gate);
    stopping.join().unwrap();
    let reply = loop {
        let line = replies.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let message: serde_json::Value = serde_json::from_str(&line).unwrap();
        if message["id"] == 3 { break message; }
    };
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(reply["errorName"], "Error", "{reply}");
    assert_eq!(reply["error"], "the index builder is stopping", "{reply}");
}

#[test]
fn zit_catch_up_layer_fails_with_the_jobs_own_failure() {
    let f = Fixture::new("catch-up-layer-job-failure");
    let root = f.layer.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
    });
    let ensured = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    assert!(::builder::registry::unregister_project(&f.state, &f.layer).unwrap());
    let reply = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 600_000}));
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(reply["errorName"], "Error", "{reply}");
    assert_eq!(reply["error"], format!("{root} is no longer registered over a base"), "{reply}");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_catch_up_layer_outlasts_a_held_writer_lock_with_timed_out_and_a_later_call_answers_caught_up() {
    struct HeldRebuild {
        child: std::process::Child,
        path: PathBuf,
    }
    impl Drop for HeldRebuild {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
            let _ = std::fs::remove_file(&self.path);
        }
    }

    let f = Fixture::new("catch-up-layer-lock");
    let root = f.layer.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
    });
    let ensured = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    f.mark();
    let end = format!(" job end catch-up {root} ok");
    let previous_ends = jobs.all().iter().filter(|line| line.ends_with(&end)).count();
    let held = HeldRebuild {
        child: std::process::Command::new("cat").stdin(std::process::Stdio::piped()).spawn().unwrap(),
        path: ::host_lock::writer::writer_pid_path(&f.layer, ::host_lock::writer::REBUILD_LOCK_FILE),
    };
    std::fs::write(&held.path, json!({"pid": held.child.id(), "mode": "rebuild"}).to_string()).unwrap();
    let timed_out = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 1_500}));
    assert_eq!(timed_out["ok"], true, "{timed_out}");
    assert_eq!(timed_out["result"], json!({"kind": "timedOut"}), "{timed_out}");
    drop(held);
    assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&end)).count() > previous_ends), "{:?}", jobs.all());
    let caught_up = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 600_000}));
    assert_eq!(caught_up["ok"], true, "{caught_up}");
    assert_eq!(caught_up["result"], json!({"kind": "caughtUp"}), "{caught_up}");
    assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
    wire.close();
    serving.join().unwrap();
}
