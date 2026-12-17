// codechi:test rit
//! The builder service over JSON lines on a temp repository: a second builder (another process) holds nothing while
//! the first owns `writer.pid`, and takes the root once `release` frees it; a maintenance window queued before a sync
//! lets the sync run first and still answers its four steps in order. Waits observe a message, an event, or the queue
//! state; elapsed time alone never proves work happened. The tests that need a real OS file event (a cold build, then
//! an edit through the watcher and a queued `watch-sync` job) are in crates/builder/tests/validation/main.rs.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use ::store::Store;
use ::builder::BuilderRequest;
use ::builder::BuilderService;
use ::builder::BuilderServiceOptions;
use ::builder::JobKind;
use ::builder::MaintenanceReport;
use ::builder::QueueState;
use ::builder::StepOutcome;
use ::builder::SyncAnswer;
use ::builder::MAINTENANCE_ROOT;

use crate::builder_service_support::{in_process, options, JobLines, OtherBuilder, CHILD_STATE_DIR};
use crate::support::{temp_tree, write};

/// Hang guard for queue and maintenance observations, independent of file-event delivery.
const LONG: Duration = Duration::from_secs(60);

#[test]
fn rit_a_second_builder_holds_nothing_while_the_first_owns_the_root_and_takes_it_once_released() {
    let tree = temp_tree("builder-service-two");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let options = ::index::IndexOptions::default();
    ::index::index_repo(&repo, &store, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();

    let mut first = OtherBuilder::start(&tree.root.join("first-state"));
    assert_eq!(first.wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(first.wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    let owner = read_writer_lock(&repo, WRITER_LOCK_FILE).expect("the first builder holds writer.pid");
    assert_ne!(owner.pid, std::process::id());

    let (mut second, jobs, serving) = in_process(&tree.root.join("second-state"));
    assert_eq!(second.request("ensure", json!({ "projectPath": root }))["result"], json!({ "kind": "ready", "root": root }));
    assert_eq!(second.request("sync", json!({ "root": root }))["result"], json!({ "filesChanged": 0 }));
    assert!(second.wait_for(|seen| seen.iter().any(|m| m["op"] == "freshness" && m["state"]["watching"] == false)));
    assert!(!jobs.all().iter().any(|l| l.contains(" job start catch-up ") || l.contains(" job start sync ")));
    assert_eq!(read_writer_lock(&repo, WRITER_LOCK_FILE).map(|w| w.pid), Some(owner.pid), "the owner's record stays");

    assert_eq!(first.wire.request("release", json!({ "root": root }))["ok"], true);
    assert!(
        second.wait_for(|seen| seen.iter().any(|m| m["op"] == "freshness" && m["state"]["watching"] == true)),
        "the second builder takes the root over"
    );
    assert_eq!(second.request("caughtUp", json!({ "root": root }))["ok"], true);
    assert!(jobs.ended_ok("catch-up", &root));
    assert_eq!(read_writer_lock(&repo, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    second.close();
    serving.join().unwrap();
}

/// The first builder of the test above, in its own process: serves the request lines on stdin and writes its
/// messages to stdout until stdin closes. Does nothing when run without the state dir that test gives it.
#[test]
#[ignore = "the second process of rit_a_second_builder_holds_nothing_while_the_first_owns_the_root_and_takes_it_once_released"]
fn rit_second_process() {
    let Ok(state_dir) = std::env::var(CHILD_STATE_DIR) else { return };
    let (to_stdout, out) = mpsc::channel::<String>();
    let writer = std::thread::spawn(move || {
        let mut stdout = std::io::stdout();
        for line in out {
            let _ = stdout.write_all(line.as_bytes()).and_then(|()| stdout.flush());
        }
    });
    let (requests, inbox) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if requests.send(line).is_err() {
                return;
            }
        }
    });
    let service = BuilderService::start(options(Path::new(&state_dir), to_stdout, Arc::new(JobLines::default()))).unwrap();
    service.serve(inbox);
    drop(service);
    let _ = writer.join();
}

/// Polls the public queue snapshot until `check` holds, at most `LONG`; the snapshot is the observation, not the wait.
fn wait_queue(service: &BuilderService, check: impl Fn(&QueueState) -> bool) -> QueueState {
    let deadline = Instant::now() + LONG;
    loop {
        let state = service.queue_state();
        if check(&state) {
            return state;
        }
        assert!(Instant::now() < deadline, "the expected jobs did not wait on the queue: {state:?}");
        // Polling cannot subscribe to the service's private change notification.
        std::thread::sleep(Duration::from_millis(10).min(deadline.saturating_duration_since(Instant::now())));
    }
}

/// Wraps `options.job_log` so every line still reaches its recorder, and the first `job start maintain-pins` line
/// then says so on the returned receiver and waits for the returned sender (at most `LONG`). The runner writes that
/// line without the service lock, right before it runs the job, so the leased pins job holds the runner meanwhile.
fn blocking_job_log(options: &mut BuilderServiceOptions) -> (Receiver<()>, Sender<()>) {
    let (began, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (began, released, held) = (Mutex::new(began), Mutex::new(released), AtomicBool::new(false));
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line: &str| {
        forward(line);
        if line.contains(" job start maintain-pins ") && !held.swap(true, Ordering::SeqCst) {
            let _ = began.lock().unwrap().send(());
            let _ = released.lock().unwrap().recv_timeout(LONG);
        }
    });
    (entered, release)
}

/// The reply to request `id` among the service's message lines, reading more into `seen` as needed (at most `LONG`).
fn reply_to(messages: &Receiver<String>, seen: &mut Vec<Value>, id: u64) -> Value {
    let deadline = Instant::now() + LONG;
    loop {
        if let Some(found) = seen.iter().find(|m| m["id"] == id) {
            return found.clone();
        }
        let line = messages.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("a reply");
        seen.push(serde_json::from_str(&line).unwrap());
    }
}

#[test]
fn rit_a_maintenance_window_queued_before_a_sync_lets_the_sync_finish_first_and_answers_every_step() {
    let tree = temp_tree("builder-service-maintenance");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let index_options = ::index::IndexOptions::default();
    ::index::index_repo(&repo, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
    let root = repo.to_string_lossy().into_owned();
    let (to_wire, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut service_options = options(&tree.root.join("state"), to_wire, jobs.clone());
    let (entered, release) = blocking_job_log(&mut service_options);
    let service = BuilderService::start(service_options).unwrap();
    let mut seen = Vec::new();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.clone(), anchor_root: None, folder: None });
    assert_eq!(reply_to(&messages, &mut seen, 1)["result"], json!({ "kind": "ready", "root": root }));
    service.handle(BuilderRequest::CaughtUp { id: 2, root: root.clone(), folder: None });

    std::thread::scope(|scope| {
        let service = &service;
        scope.spawn(move || service.handle(BuilderRequest::RunMaintenance { id: 3 }));
        entered.recv_timeout(LONG).expect("the first window reaches its pins step");
        scope.spawn(move || service.handle(BuilderRequest::RunMaintenance { id: 4 }));
        let queued = wait_queue(service, |state| {
            state.waiting.iter().filter(|job| job.kind.is_maintenance())
                .map(|job| (job.kind, job.root.as_str())).collect::<Vec<_>>()
                == [
                    (JobKind::MaintainCleanUp, MAINTENANCE_ROOT),
                    (JobKind::MaintainTruncateWal, root.as_str()),
                    (JobKind::MaintainRemoveGone, MAINTENANCE_ROOT),
                    (JobKind::MaintainPins, MAINTENANCE_ROOT),
                ]
        });
        let window_ids: Vec<String> = queued.waiting.iter().filter(|job| job.kind.is_maintenance())
            .map(|job| job.id.clone()).collect();
        let sync_root = root.clone();
        scope.spawn(move || service.handle(BuilderRequest::Sync { id: 5, root: sync_root, folder: None }));
        wait_queue(service, |state| {
            window_ids.iter().all(|id| state.waiting.iter().any(|job| &job.id == id))
                && state.waiting.iter().any(|job| job.kind == JobKind::Sync && job.root == root)
        });
        release.send(()).unwrap();
    });

    assert_eq!(reply_to(&messages, &mut seen, 3)["ok"], true);
    let synced = reply_to(&messages, &mut seen, 5)["result"].clone();
    assert_eq!(synced["filesChanged"], 0);
    let sync: SyncAnswer = serde_json::from_value(synced["sync"].clone()).expect("the whole sync result");
    assert_eq!((sync.success, sync.added, sync.modified, sync.removed), (true, vec![], vec![], vec![]));
    let answered = reply_to(&messages, &mut seen, 4);
    assert_eq!(answered["ok"], true, "{answered}");
    let report: MaintenanceReport = serde_json::from_value(answered["result"].clone()).unwrap();
    let steps: Vec<(&str, Option<&str>)> =
        report.steps.iter().map(|step| (step.step.as_str(), step.root.as_deref())).collect();
    assert_eq!(
        steps,
        [
            ("maintain-clean-up", None),
            ("maintain-truncate-wal", Some(root.as_str())),
            ("maintain-remove-gone", None),
            ("maintain-pins", None),
        ]
    );
    assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);

    let tails: Vec<String> = jobs.all().iter().map(|line| line.split_once(' ').unwrap().1.to_string()).collect();
    let released = tails.iter().position(|tail| tail.starts_with("job end maintain-pins ")).unwrap();
    // A watch-sync of the fixture's own file events can queue at any time; the order under test is the sync's and
    // the window's, so watch-sync jobs are left out.
    let starts: Vec<&String> = tails[released + 1..]
        .iter()
        .filter(|tail| tail.starts_with("job start ") && !tail.starts_with("job start watch-sync "))
        .collect();
    assert_eq!(starts.first().map(|tail| tail.as_str()), Some(format!("job start sync {root}").as_str()), "{tails:?}");
    assert_eq!(starts.len(), 5, "then the second window's four jobs: {tails:?}");
    service.stop(LONG);
}
