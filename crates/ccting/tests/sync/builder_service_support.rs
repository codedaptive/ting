//! A builder service driven over a pair of in-memory line channels, and the same service in a second process (this
//! test binary run again, its stdin and stdout the channels), for the builder service tests.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{ChildStdin, Command, Stdio};

use crate::builder_process_support::LIMIT as END_WAIT;
use crate::test_child::TestChild;
use crate::test_service_thread::TestServiceThread;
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

/// Hang guard for real job events, file events and replies under machine load, not a bound under test.
pub const EVENT_HANG_GUARD: Duration = Duration::from_secs(600);
/// The service's configured bound for opening a held root, a timing under test.
pub const OPEN_WAIT: Duration = Duration::from_secs(60);
/// Set in the second process: the state dir its service uses.
pub const CHILD_STATE_DIR: &str = "CCTING_BUILDER_TEST_CHILD_STATE";

struct NoFaults;

impl ::host_lock::fault_log::FaultLog for NoFaults {
    fn record(&self, _: &::host_lock::fault_log::Fault) {}
}

/// The `builder.log` lines a service wrote, which a test waits on.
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
        let deadline = Instant::now() + EVENT_HANG_GUARD;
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
    pub seen: Vec<Value>,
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

    /// Ends the requests: the side serving them stops once the ones running are answered.
    pub fn close(&mut self) {
        self.requests.lock().unwrap().take();
    }
}

/// Options with fast retry and poll periods (50 ms and 20 ms), a 60 s open bound, and a fixed watch
/// policy (on, 200 ms debounce); messages go to `send` as lines, job lines to `jobs`. The home is a temporary
/// directory the `watch_options` closure owns, so it lasts as long as the service, never the real home.
pub fn options(state_dir: &Path, send: Sender<String>, jobs: Arc<JobLines>) -> BuilderServiceOptions {
    let send = Mutex::new(send);
    let home = ::shared::test_support::TempDir::new("builder-service-home");
    BuilderServiceOptions {
        state_dir: state_dir.to_path_buf(),
        home: Some(home.path.clone()),
        send: Arc::new(move |message: &BuilderToServer| {
            let _ = send.lock().unwrap().send(message.to_line());
        }),
        job_log: Arc::new(move |line: &str| jobs.push(line)),
        log: Arc::new(|_: &str| {}),
        fault_log: Arc::new(NoFaults),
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

/// A service in this process on `state_dir`, served on a thread; its job lines are the second value.
/// The serving guard closes the request pipe and joins on drop, including unwinding before an explicit join.
/// Residual limit: missing end after 60 s fails teardown; a stuck handler or writer may then outlive its tree.
pub fn in_process(state_dir: &Path) -> (Wire, Arc<JobLines>, TestServiceThread) {
    in_process_with(state_dir, |_| {})
}

/// `in_process` with the service's options changed by `edit` first.
pub fn in_process_with(
    state_dir: &Path,
    edit: impl FnOnce(&mut BuilderServiceOptions),
) -> (Wire, Arc<JobLines>, TestServiceThread) {
    let (to_wire, messages) = mpsc::channel();
    let (requests, inbox) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut options = options(state_dir, to_wire, jobs.clone());
    edit(&mut options);
    let service = BuilderService::start(options).unwrap();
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
    (Wire { requests, messages, seen: Vec::new(), next_id: 0 }, jobs, serving)
}

/// The same service in a second process: this test binary run again on `builder_service::rit_second_process`, which
/// serves its stdin and writes its messages to stdout. Killed when dropped.
pub struct OtherBuilder {
    pub wire: Wire,
    _child: TestChild,
}

impl OtherBuilder {
    pub fn start(state_dir: &Path) -> OtherBuilder {
        let mut child = TestChild(Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "builder_service::rit_second_process", "--ignored", "--nocapture", "--test-threads=1"])
            .env(CHILD_STATE_DIR, state_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap());
        let stdin: ChildStdin = child.0.stdin.take().unwrap();
        let stdout = child.0.stdout.take().unwrap();
        let (requests, outgoing) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            let mut stdin = stdin;
            for line in outgoing {
                if stdin.write_all(line.as_bytes()).and_then(|()| stdin.flush()).is_err() {
                    return;
                }
            }
        });
        let (incoming, messages) = mpsc::channel();
        std::thread::spawn(move || {
            // The test harness writes its own text too (`test ... ` with no newline before the first message), so a
            // message is read from its opening `{"`.
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Some(at) = line.find("{\"") else { continue };
                if incoming.send(line[at..].to_string()).is_err() {
                    return;
                }
            }
        });
        let requests = Arc::new(Mutex::new(Some(requests)));
        OtherBuilder { wire: Wire { requests, messages, seen: Vec::new(), next_id: 0 }, _child: child }
    }
}
