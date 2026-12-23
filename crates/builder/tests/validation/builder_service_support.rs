//! A builder service driven over a pair of in-memory line channels, for the builder's validation tests. `JobLines`
//! (here with `wait_for_within`), `Wire` (here with `freshness` and `drain`), which the original does not have,
//! `options`, `in_process`, `EVENT_HANG_GUARD` and `OPEN_WAIT` mirror the same items in
//! crates/tessera/tests/sync/builder_service_support.rs (`in_process` there is `in_process_with` and no options edit),
//! except that here the service's `log` lines are recorded too, in a second `JobLines`, so a failed wait can show
//! them; `END_WAIT` mirrors `LIMIT` in crates/tessera/tests/sync/builder_process_support.rs.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;
use ::builder::BuilderService;
use ::builder::BuilderServiceOptions;
use ::builder::BuilderTimings;
use ::builder::BuilderToServer;
use ::builder::SystemClock;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
use ::watch_sync::WatchSyncOptions;

use crate::test_service_thread::TestServiceThread;

/// Hang guard for real job events, file events and replies under machine load, not a bound under test.
pub const EVENT_HANG_GUARD: Duration = Duration::from_secs(600);
/// The service's configured bound for opening a held root, a timing under test.
pub const OPEN_WAIT: Duration = Duration::from_secs(60);
/// Teardown ceiling for a test service's stop and join, allowing it time to end under load.
pub const END_WAIT: Duration = Duration::from_secs(60);

/// Lines a service wrote to one of its sinks: its job lines (`builder.log`), which a test waits on, or its `log`.
#[derive(Default)]
pub struct JobLines {
    lines: Mutex<Vec<String>>,
    added: Condvar,
}

impl JobLines {
    fn push(&self, line: &str) {
        self.lines.lock().unwrap().push(line.to_string());
        self.added.notify_all();
    }

    pub fn all(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }

    /// Whether a job of `kind` on `root` has ended ok.
    pub fn ended_ok(&self, kind: &str, root: &str) -> bool {
        self.all().iter().any(|l| l.ends_with(&format!(" job end {kind} {root} ok")))
    }

    /// Waits for a successful job end under `EVENT_HANG_GUARD`; returns whether it arrived.
    pub fn wait_ended_ok(&self, kind: &str, root: &str) -> bool {
        let end = format!(" job end {kind} {root} ok");
        self.wait_for(|lines| lines.iter().any(|line| line.ends_with(&end)))
    }

    /// Checks `check` at each job line under `EVENT_HANG_GUARD`, including lines already recorded.
    pub fn wait_for(&self, check: impl Fn(&[String]) -> bool) -> bool {
        self.wait_for_within(EVENT_HANG_GUARD, check)
    }

    /// Checks `check` at each job line for up to `bound`, including lines already recorded; returns whether it held.
    pub fn wait_for_within(&self, bound: Duration, check: impl Fn(&[String]) -> bool) -> bool {
        let deadline = Instant::now() + bound;
        let mut lines = self.lines.lock().unwrap();
        loop {
            if check(&lines) {
                return true;
            }
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            lines = self.added.wait_timeout(lines, deadline - now).unwrap().0;
        }
    }
}

/// One side of a wire: request lines go out, message lines come in. Every message read is kept in `seen`.
pub struct Wire {
    requests: Arc<Mutex<Option<Sender<String>>>>,
    messages: Receiver<String>,
    seen: Vec<Value>,
    next_id: u64,
}

impl Wire {
    /// Sends `{ "id", "op", ...fields }` and returns its reply, reading the pushes before it into `seen`.
    pub fn request(&mut self, op: &str, fields: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        let mut request = serde_json::json!({ "id": id, "op": op });
        request.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        self.requests.lock().unwrap().as_ref().unwrap().send(format!("{request}\n")).unwrap();
        let found = self.wait_for(|seen| seen.iter().any(|m| m["id"] == id));
        assert!(found, "no reply to {request}");
        self.seen.iter().find(|m| m["id"] == id).unwrap().clone()
    }

    /// Reads messages until `check` holds under `EVENT_HANG_GUARD`; returns whether it did.
    pub fn wait_for(&mut self, check: impl Fn(&[Value]) -> bool) -> bool {
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        while !check(&self.seen) {
            let Ok(line) = self.messages.recv_timeout(deadline.saturating_duration_since(Instant::now())) else {
                return false;
            };
            self.seen.push(serde_json::from_str(&line).unwrap());
        }
        true
    }

    /// Reads every message already pushed into `seen` without waiting, so a failure message can show them all.
    pub fn drain(&mut self) {
        while let Ok(line) = self.messages.try_recv() {
            self.seen.push(serde_json::from_str(&line).unwrap());
        }
    }

    /// The `freshness` states pushed for `root`, in order.
    pub fn freshness(&self, root: &str) -> Vec<Value> {
        self.seen.iter().filter(|m| m["op"] == "freshness" && m["state"]["root"] == root).map(|m| m["state"].clone()).collect()
    }

    /// Ends the requests: the side serving them stops once the ones running are answered.
    pub fn close(&mut self) {
        self.requests.lock().unwrap().take();
    }
}

/// Options with fast retry and poll periods (50 ms and 20 ms), a 60 s open bound, and a fixed watch
/// policy (on, 200 ms debounce); messages go to `send` as lines, job lines to `jobs`, `log` lines to `log`. The home is
/// a temporary directory the `watch_options` closure owns, so it lasts as long as the service, never the real home.
pub fn options(state_dir: &Path, send: Sender<String>, jobs: Arc<JobLines>, log: Arc<JobLines>) -> BuilderServiceOptions {
    let send = Mutex::new(send);
    let home = ::shared::test_support::TempDir::new("builder-service-home");
    BuilderServiceOptions {
        state_dir: state_dir.to_path_buf(),
        home: Some(home.path.clone()),
        send: Arc::new(move |message: &BuilderToServer| {
            let _ = send.lock().unwrap().send(message.to_line());
        }),
        job_log: Arc::new(move |line: &str| jobs.push(line)),
        log: Arc::new(move |line: &str| log.push(line)),
        fault_log: Arc::new(::host_lock::fault_log::RecordingFaultLog::default()),
        watch_options: Arc::new(move || {
            let _keep_home = &home;
            let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
            let watch = WatchOptions { debounce: Duration::from_millis(200), probe, ..WatchOptions::default() };
            WatchSyncOptions { watch, ..WatchSyncOptions::default() }
        }),
        timing: BuilderTimings {
            open_wait: OPEN_WAIT,
            own_retry: Duration::from_millis(50),
            poll: Duration::from_millis(20),
            ..BuilderTimings::default()
        },
        clock: Arc::new(SystemClock),
        housekeeping: None,
        worker: None,
        reservations: Arc::new(::builder::UnboundedReservations::default()),
        env: Arc::new(|name: &str| std::env::var(name).ok()),
    }
}

/// A service in this process on `state_dir`, served on a thread; its job lines are the second value, its `log`
/// lines the third.
/// The serving guard closes the request pipe and joins on drop, including unwinding before an explicit join.
/// Residual limit: missing end after 60 s fails teardown; a stuck handler or writer may then outlive its tree.
pub fn in_process(state_dir: &Path) -> (Wire, Arc<JobLines>, Arc<JobLines>, TestServiceThread) {
    let (to_wire, messages) = mpsc::channel();
    let (requests, inbox) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let log = Arc::new(JobLines::default());
    let service = BuilderService::start(options(state_dir, to_wire, jobs.clone(), log.clone())).unwrap();
    let requests = Arc::new(Mutex::new(Some(requests)));
    let (ended, finished) = mpsc::channel();
    let serving = TestServiceThread {
        requests: requests.clone(),
        thread: Some(std::thread::spawn(move || {
            service.serve(inbox);
            let began = Instant::now();
            service.stop(END_WAIT);
            // stop waits on runner end until its deadline. Returning sooner proves it observed end and joined;
            // expiry is a teardown failure, not a claim that a detached writer is safe to remove beneath.
            assert!(began.elapsed() < END_WAIT, "service teardown reached 60 s; a writer may outlive its tree");
            drop(service);
            let _ = ended.send(());
        })),
        finished,
    };
    (Wire { requests, messages, seen: Vec::new(), next_id: 0 }, jobs, log, serving)
}
