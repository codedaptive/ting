// codechi:test zit

use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderQueue, BuilderRequest, BuilderService, JobKind, Lane, Runner, SystemClock};
use ::repo_state::GitVcs;

use crate::builder_process_support::{index, wait_for, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_asked_sync_follows_its_open_ahead_of_unasked_opens() {
    let tree = temp_tree("asked-sync-follows-open");
    let base = tree.root.join("base");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    index(&base);
    let roots: Vec<String> = ["running", "older1", "older2", "layer"].iter().map(|name| {
        let root = tree.root.join(name);
        git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
        register_project_over(&state, &root, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }, &GitVcs::default()).unwrap();
        root.to_str().unwrap().to_owned()
    }).collect();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let running_start = format!(" job start open {}", roots[0]);
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&running_start) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    service.handle(BuilderRequest::CatchUpStart { id: 1, root: roots[3].clone(), folder: None });
    assert!(jobs.wait_ended_ok("open", &roots[3]));
    service.handle(BuilderRequest::Release { id: 2, root: roots[3].clone(), folder: None });
    service.handle(BuilderRequest::CatchUpStart { id: 3, root: roots[0].clone(), folder: None });
    starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
    for (id, root) in [(4, &roots[1]), (5, &roots[2]), (6, &roots[3])] {
        service.handle(BuilderRequest::CatchUpStart { id, root: root.clone(), folder: None });
    }
    std::thread::scope(|scope| {
        let service_ref = &service;
        let layer = roots[3].clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::Sync { id: 7, root: layer, folder: None }));
        let promoted = wait_for(|| service.queue_state().waiting.first().is_some_and(|job| job.root == roots[3]));
        release.send(()).unwrap();
        assert!(promoted, "layer open was not promoted: {:?}", service.queue_state());
    });
    assert!(jobs.wait_ended_ok("open", &roots[2]));
    let reply = loop {
        let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if value["id"] == 7 { break value; }
    };
    assert_eq!(reply["ok"], true, "{reply}");
    let lines = jobs.all();
    let running = lines.iter().position(|line| line.ends_with(&format!(" job start open {}", roots[0]))).unwrap();
    let order: Vec<_> = lines[running + 1..].iter().filter_map(|line| {
        let (_, job) = line.split_once(" job start ")?;
        let (kind, root) = job.split_once(' ')?;
        let name = Path::new(root).file_name()?.to_str()?;
        Some(format!("{kind} {name}"))
    }).collect();
    assert_eq!(order, ["open layer", "sync layer", "open older1", "open older2"]);
    service.stop(LIMIT);
}

#[test]
fn zit_asked_layer_carries_earlier_root_and_base_jobs() {
    let tree = temp_tree("asked-layer-dependencies");
    let base = tree.root.join("base");
    let sibling = tree.root.join("sibling");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    for root in [&sibling, &layer] {
        git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
        register_project_over(&state, root, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }, &GitVcs::default()).unwrap();
    }
    let mut queue = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
    for (kind, root) in [
        (JobKind::Open, &sibling),
        (JobKind::ColdBuild, &base),
        (JobKind::CatchUp, &base),
        (JobKind::Open, &layer),
        (JobKind::Sync, &layer),
    ] {
        queue.enqueue(kind, root.to_str().unwrap(), None, &[]).unwrap();
    }
    assert!(queue.lease(&Runner { repo: "unrelated".into(), lane: Lane::Overlay }).is_none());
    queue.ask(layer.to_str().unwrap(), None);
    let order: Vec<_> = queue.state().waiting.iter().map(|job| {
        (Path::new(&job.root).file_name().unwrap().to_str().unwrap().to_owned(), job.kind)
    }).collect();
    assert_eq!(order, [
        ("base".into(), JobKind::ColdBuild),
        ("base".into(), JobKind::CatchUp),
        ("layer".into(), JobKind::Open),
        ("layer".into(), JobKind::Sync),
        ("sibling".into(), JobKind::Open),
    ]);
}
