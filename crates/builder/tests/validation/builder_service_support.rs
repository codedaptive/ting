use ::builder::BuilderMachine;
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

struct OneCore;

impl BuilderMachine for OneCore {
    fn cores(&self) -> usize {
        1
    }

    fn available_memory(&self) -> u64 {
        0
    }

    fn resident_memory(&self) -> u64 {
        0
    }
}

pub const EVENT_HANG_GUARD: Duration = Duration::from_secs(600);
pub const OPEN_WAIT: Duration = Duration::from_secs(60);
pub const END_WAIT: Duration = Duration::from_secs(60);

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

    pub fn ended_ok(&self, kind: &str, root: &str) -> bool {
        self.all().iter().any(|l| l.ends_with(&format!(" job end {kind} {root} ok")))
    }

    pub fn wait_ended_ok(&self, kind: &str, root: &str) -> bool {
        let end = format!(" job end {kind} {root} ok");
        self.wait_for(|lines| lines.iter().any(|line| line.ends_with(&end)))
    }

    pub fn wait_for(&self, check: impl Fn(&[String]) -> bool) -> bool {
        self.wait_for_within(EVENT_HANG_GUARD, check)
    }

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

pub struct Wire {
    requests: Arc<Mutex<Option<Sender<String>>>>,
    messages: Receiver<String>,
    seen: Vec<Value>,
    next_id: u64,
}

impl Wire {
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

    pub fn drain(&mut self) {
        while let Ok(line) = self.messages.try_recv() {
            self.seen.push(serde_json::from_str(&line).unwrap());
        }
    }

    pub fn freshness(&self, root: &str) -> Vec<Value> {
        self.seen.iter().filter(|m| m["op"] == "freshness" && m["state"]["root"] == root).map(|m| m["state"].clone()).collect()
    }

    pub fn close(&mut self) {
        self.requests.lock().unwrap().take();
    }
}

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
        machine: Arc::new(OneCore),
        housekeeping: None,
        env: Arc::new(|name: &str| std::env::var(name).ok()),
    }
}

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
