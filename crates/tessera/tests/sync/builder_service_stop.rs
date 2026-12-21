// codechi:test zit
use std::sync::{mpsc, Arc};
use std::time::Duration;

use ::builder::{BuilderQueue, BuilderQueueError, BuilderRequest, BuilderService, SystemClock};
use ::host_lock::writer::{read_writer_lock, WRITER_LOCK_FILE};
use serde_json::Value;

use crate::builder_process_support::index;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{temp_tree, write};

pub(super) fn request(service: &BuilderService, messages: &mpsc::Receiver<String>, request: BuilderRequest) -> Value {
    let id = request.id();
    service.handle(request);
    messages.try_iter().map(|line| serde_json::from_str::<Value>(&line).unwrap())
        .find(|message| message["id"] == id).expect("handle sent no reply")
}

fn stop_and_join(service: &BuilderService) {
    service.stop(EVENT_HANG_GUARD);
    assert_eq!(service.await_teardown(EVENT_HANG_GUARD), Some(3));
}

#[test]
fn one_service_at_a_time_uses_a_state_dir() {
    let tree = temp_tree("service-start");
    let (send, _messages) = mpsc::channel();
    let opts = options(&tree.root, send, Arc::new(JobLines::default()));
    let first = BuilderService::start(opts.clone()).unwrap();
    assert!(matches!(BuilderService::start(opts.clone()), Err(BuilderQueueError::Busy { .. })));
    stop_and_join(&first);
    drop(first);
    let next = BuilderService::start(opts).unwrap();
    stop_and_join(&next);
}

#[test]
fn rit_ensure_after_stop_does_not_write_a_cold_build() {
    let tree = temp_tree("service-stopped-new-root");
    let root = tree.root.join("repo");
    write(&root, "src/a.rs", "pub fn a() {}\n");
    let state = tree.root.join("state");
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&state, send, jobs.clone())).unwrap();
    stop_and_join(&service);
    let before = service.queue_state();
    let reply = request(&service, &messages, BuilderRequest::Ensure {
        id: 1, project_path: root.to_str().unwrap().into(), anchor_root: None, folder: None,
    });
    assert_eq!(service.queue_state(), before, "{reply}");
    drop(service);
    let queue = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
    assert_eq!(queue.state().waiting, before.waiting);
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
}

#[test]
fn rit_stop_releases_every_hold_and_refuses_what_comes_after() {
    let tree = temp_tree("service-stop");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_str().unwrap();
    let (send, messages) = mpsc::channel();
    let opts = options(&tree.root.join("state"), send, Arc::new(JobLines::default()));
    let service = BuilderService::start(opts).unwrap();
    let ready = request(&service, &messages, BuilderRequest::Ensure {
        id: 1, project_path: root.into(), anchor_root: None, folder: None,
    });
    assert_eq!(ready["result"]["kind"], "ready", "{ready}");
    service.handle(BuilderRequest::CaughtUp { id: 2, root: root.into(), folder: None });
    assert!(read_writer_lock(&repo, WRITER_LOCK_FILE).is_some());
    stop_and_join(&service);
    assert!(service.freshness(&repo).is_none());
    assert_eq!(read_writer_lock(&repo, WRITER_LOCK_FILE), None);
    let reply = request(&service, &messages, BuilderRequest::Sync { id: 3, root: root.into(), folder: None });
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["errorName"], "NotHeldError");
    assert_eq!(reply["error"], format!("{root} is not held by the index builder"));
    service.stop(Duration::ZERO);
}

#[test]
fn teardown_joins_the_runner_that_ran_a_job() {
    let tree = temp_tree("stop-join-runner");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_str().unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    let reply = request(&service, &messages, BuilderRequest::Ensure {
        id: 1, project_path: root.into(), anchor_root: None, folder: None,
    });
    assert_eq!(reply["result"]["kind"], "building", "{reply}");
    assert!(jobs.wait_ended_ok("cold-build", root), "{:?}", jobs.all());
    assert!(jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))));
    stop_and_join(&service);
    assert!(service.runners().is_empty());
}
