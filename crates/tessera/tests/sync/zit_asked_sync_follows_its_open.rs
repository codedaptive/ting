// codechi:test zit

use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService};
use ::repo_state::GitVcs;

use crate::builder_process_support::{index, wait_for, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_asked_sync_follows_its_open_ahead_of_unasked_opens() {
    let cases: Vec<_> = ["sync", "catch-up", "watch-sync", "join-running"].into_iter().map(|kind| {
        (kind, std::thread::spawn(move || asked_follows_open(kind)))
    }).collect();
    let failed: Vec<_> = cases.into_iter().filter_map(|(kind, row)| row.join().err().map(|_| kind)).collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn asked_follows_open(kind: &str) {
    let tree = temp_tree(&format!("asked-{kind}-follows-open"));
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
    let sync_start = format!(" job start sync {}", roots[3]);
    let (sync_started, sync_starts) = mpsc::channel();
    let (sync_release, sync_released) = mpsc::channel::<()>();
    let sync_released = Mutex::new(sync_released);
    let gate_sync = kind == "join-running";
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line: &str| {
        forward(line);
        if line.ends_with(&running_start) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
        if gate_sync && line.ends_with(&sync_start) {
            let _ = sync_started.send(());
            let _ = sync_released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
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
    write(Path::new(&roots[3]), "file.rs", "pub fn changed() {}\n");
    std::thread::scope(|scope| {
        let service_ref = &service;
        let layer = roots[3].clone();
        let request = match kind {
            "sync" | "join-running" => BuilderRequest::Sync { id: 7, root: layer, folder: None },
            "catch-up" => BuilderRequest::CatchUpLayer { id: 7, root: layer, timeout_ms: 600_000, folder: None },
            "watch-sync" => BuilderRequest::SyncPaths { id: 7, root: layer, paths: vec!["file.rs".into()], folder: None },
            _ => unreachable!(),
        };
        scope.spawn(move || service_ref.handle(request));
        let promoted = wait_for(|| service.queue_state().waiting.first().is_some_and(|job| job.root == roots[3]));
        release.send(()).unwrap();
        assert!(promoted, "{kind}: layer open was not promoted: {:?}", service.queue_state());
        if gate_sync {
            sync_starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
            assert!(!service.queue_state().waiting.iter().any(|job| job.root == roots[3]), "{kind}");
            sync_release.send(()).unwrap();
        }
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
    let expected_kind = if gate_sync { "sync" } else { kind };
    assert_eq!(order, ["open layer".to_owned(), format!("{expected_kind} layer"), "open older1".into(), "open older2".into()], "{kind}");
    if gate_sync {
        assert_eq!(lines.iter().filter(|line| line.ends_with(&format!(" job start sync {}", roots[3]))).count(), 1, "{kind}");
    }
    service.stop(LIMIT);
}

