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
use ::store_location::database_path;
use ::store_handle::Store;
use ::builder_protocol::BuilderRequest;
use ::builder_service::BuilderService;
use ::builder_holds::BuilderServiceOptions;
use ::builder_queue::JobKind;
use ::builder_protocol::MaintenanceReport;
use ::builder_queue::QueueState;
use ::builder_protocol::StepOutcome;
use ::builder_protocol::SyncAnswer;
use ::builder_queue::MAINTENANCE_ROOT;

use crate::builder_service_support::{in_process, options, JobLines, OtherBuilder, CHILD_STATE_DIR};
use crate::support::{temp_tree, write};

/// Hang guard for queue and maintenance observations, independent of file-event delivery.
const LONG: Duration = Duration::from_secs(60);

#[test]
fn builder_ownership_handoff() {
    if let Some(dir) = std::env::var_os(CHILD_STATE_DIR) {
        return serve_first_builder(Path::new(&dir));
    }
    let tree = temp_tree("builder-service-two");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let options = ::index_types::IndexOptions::default();
    ::index_build::index_repo(&repo, &store, &options, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap();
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
/// messages to stdout until stdin closes.
fn serve_first_builder(state_dir: &Path) {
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
    let service = BuilderService::start(options(state_dir, to_stdout, Arc::new(JobLines::default()))).unwrap();
    service.serve(inbox);
    drop(service);
    let _ = writer.join();
}

mod maintenance;
