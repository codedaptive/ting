// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ::builder::{BuilderRequest, BuilderService, QueueClock};
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use ::store::registry::{Registry, StoreState};

use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};

const BRANCHES: [&str; 4] = ["main", "zone", "feature", "request"];
const MARKERS: [&str; 4] = ["mainmarker", "zonemarker", "featuremarker", "requestmarker"];

struct Chain {
    _tree: TempTree,
    state: PathBuf,
    levels: Vec<PathBuf>,
}

impl Chain {
    fn new() -> Self {
        let tree = temp_tree("catch-up-deadline-keeps-work");
        let main = tree.root.join("main");
        write(&main, "inside/main.rs", "pub fn mainmarker() {}\n");
        write(&main, "outside/omitted.rs", "pub fn outside_marker() {}\n");
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["config", "ccvcslib.trunk", "main"]);
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "main"]);
        let mut levels = vec![main];
        for n in 1..4 {
            let folder = tree.root.join(BRANCHES[n]);
            git(&levels[n - 1], &["worktree", "add", "-q", "-b", BRANCHES[n], folder.to_str().unwrap(), BRANCHES[n - 1]]);
            git(&levels[0], &["config", &format!("branch.{}.ccvcslibparent", BRANCHES[n]), BRANCHES[n - 1]]);
            let file = format!("inside/{}.rs", BRANCHES[n]);
            write(&folder, &file, &format!("pub fn {}() {{}}\n", MARKERS[n]));
            if n == 1 {
                for i in 0..128 {
                    write(&folder, &format!("inside/step_{i}.rs"), &format!("pub fn step_{i}() {{}}\n"));
                }
            }
            git(&folder, &["add", "."]);
            git(&folder, &["commit", "-q", "-m", BRANCHES[n]]);
            levels.push(folder);
        }
        let leaf = tree.root.join("leaf");
        git(&levels[3], &["worktree", "add", "-q", "-b", "leaf", leaf.to_str().unwrap(), "request"]);
        git(&levels[0], &["config", "branch.leaf.ccvcslibparent", "request"]);
        write(&leaf, "inside/leaf.rs", "pub fn leafmarker() {}\n");
        git(&leaf, &["add", "inside/leaf.rs"]);
        git(&leaf, &["commit", "-q", "-m", "leaf"]);
        let state = tree.root.join("state");
        Self { _tree: tree, state, levels }
    }
}

#[derive(Default)]
struct TestClock(AtomicU64);

impl QueueClock for TestClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct DeadlineFaults {
    root: PathBuf,
    send: Sender<()>,
}

impl FaultLog for DeadlineFaults {
    fn record(&self, fault: &Fault) {
        if fault.reason == FaultReason::JobDeadline && fault.folder == self.root {
            let _ = self.send.send(());
        }
    }
}

struct GenerationService {
    service: BuilderService,
    messages: Receiver<String>,
    jobs: Arc<JobLines>,
    next_id: u64,
}

impl GenerationService {
    fn start(state: &Path, root: &Path, clock: Arc<TestClock>, faults: Sender<()>) -> Self {
        let (send, messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let mut opts = options(state, send, jobs.clone());
        opts.clock = clock;
        opts.fault_log = Arc::new(DeadlineFaults { root: root.to_path_buf(), send: faults });
        opts.timing.catch_up_deadline = Duration::from_millis(100);
        let watch_options = opts.watch_options.clone();
        opts.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default)
                .insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        let service = BuilderService::start(opts).unwrap();
        Self { service, messages, jobs, next_id: 0 }
    }

    fn request(&mut self, op: &str, fields: serde_json::Value) -> serde_json::Value {
        self.next_id += 1;
        let mut request = serde_json::json!({"id": self.next_id, "op": op});
        request.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        self.service.handle(serde_json::from_value::<BuilderRequest>(request).unwrap());
        loop {
            let reply: serde_json::Value = serde_json::from_str(&self.messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if reply["id"] == self.next_id {
                return reply;
            }
        }
    }
}

impl Drop for GenerationService {
    fn drop(&mut self) {
        self.service.stop(LIMIT);
    }
}

#[test]
fn zit_catch_up_deadline_keeps_work_until_caller_reopens() {
    let chain = Chain::new();
    let folder = &chain.levels[1];
    let root = folder.to_str().unwrap();
    let clock = Arc::new(TestClock::default());
    let (faults, fault_seen) = mpsc::channel();
    let mut driver = GenerationService::start(&chain.state, folder, clock.clone(), faults);
    let (stopped, numbers) = mpsc::channel();
    let once = AtomicBool::new(false);
    let fault_seen = Mutex::new(fault_seen);
    driver.service.on_own_generation_build(Arc::new(move |number| {
        if !once.swap(true, Ordering::SeqCst) {
            clock.0.store(101, Ordering::SeqCst);
            fault_seen.lock().unwrap().recv_timeout(EVENT_HANG_GUARD).unwrap();
            stopped.send(number).unwrap();
        }
        false
    }));

    let first = driver.request("ensure", serde_json::json!({"projectPath": root}));
    assert_eq!(first["result"]["kind"], "building", "{first}");
    let number = numbers.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let failed = format!(" job end open {root} failed:");
    assert!(driver.jobs.wait_for(|lines| lines.iter().any(|line| line.contains(&failed))), "{:?}", driver.jobs.all());
    let lines = driver.jobs.all();
    let failed_at = lines.iter().position(|line| line.contains(&failed)).unwrap();
    assert!(lines[failed_at].contains("CCTING_CATCH_UP_DEADLINE_MS"), "{}", lines[failed_at]);
    let start = format!(" job start open {root}");
    let starts = lines.iter().take(failed_at + 1).filter(|line| line.ends_with(&start)).count();
    let before = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    let preparing = before.generations.iter().find(|generation| generation.generation == number).unwrap();
    assert_eq!(preparing.state, StoreState::Preparing);
    assert_eq!(driver.jobs.all().iter().filter(|line| line.ends_with(&start)).count(), starts);

    let retry = driver.request("ensure", serde_json::json!({"projectPath": root}));
    assert_eq!(retry["result"]["kind"], "building", "{retry}");
    let ended = format!(" job end open {root} ");
    assert!(driver.jobs.wait_for(|lines| lines.iter().skip(failed_at + 1).any(|line| line.contains(&ended))),
        "{:?}", driver.jobs.all());
    let lines = driver.jobs.all();
    let retry_end = lines.iter().skip(failed_at + 1).find(|line| line.contains(&ended)).unwrap();
    assert!(retry_end.ends_with(" ok"), "{retry_end}");
    let after = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    assert_eq!(after.current_generation, Some(number));
    let published = after.generations.iter().find(|generation| generation.generation == number).unwrap();
    assert_eq!(published.state, StoreState::Published);
    assert_eq!(published.file.file_name().unwrap().to_str().unwrap(), format!("ccting-own-{number}.db"));
    assert!(published.file.is_file());
}
