// codechi:test zit

use std::sync::{mpsc, Arc, Mutex};

use ::builder::{BuilderRequest, BuilderService, JobKind};

use crate::builder_process_support::{index, wait_for, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_seed_worktree_runs_before_older_unasked_base_jobs() {
    let tree = temp_tree("seed-worktree-asks");
    let source = tree.root.join("source");
    write(&source, "file.rs", "pub fn fixture() {}\n");
    git(&source, &["init", "-q"]);
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    index(&source);
    let roots: Vec<String> = ["running", "older1", "older2", "target"].iter().map(|name| {
        let root = tree.root.join(name);
        git(&source, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
        root.to_str().unwrap().to_owned()
    }).collect();
    for root in [&roots[1], &roots[2]] { index(root.as_ref()); }
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let start = format!(" job start seed {}", roots[0]);
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line: &str| {
        forward(line);
        if line.ends_with(&start) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    for (id, root) in [(1, &roots[1]), (2, &roots[2])] {
        service.handle(BuilderRequest::Ensure { id, project_path: root.clone(), anchor_root: None, folder: None });
        assert!(jobs.wait_ended_ok("catch-up", root));
    }
    std::thread::scope(|scope| {
        let service_ref = &service;
        let root = roots[0].clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::SeedWorktree { id: 3, project_path: root, folder: None }));
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        for (id, root) in [(4, &roots[1]), (5, &roots[2])] {
            service.handle(BuilderRequest::CatchUpStart { id, root: root.clone(), folder: None });
        }
        let service_ref = &service;
        let root = roots[3].clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::SeedWorktree { id: 6, project_path: root, folder: None }));
        let queued = wait_for(|| service.queue_state().waiting.iter().any(|job| job.root == roots[3] && job.kind == JobKind::Seed));
        release.send(()).unwrap();
        assert!(queued, "seed was not queued: {:?}", service.queue_state());
    });
    let older_start = format!(" job start catch-up {}", roots[2]);
    assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&older_start)).count() == 2));
    let reply = loop {
        let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if value["id"] == 6 { break value; }
    };
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["kind"], "seeded", "{reply}");
    let lines = jobs.all();
    let running = lines.iter().position(|line| line.ends_with(&format!(" job start seed {}", roots[0]))).unwrap();
    let order: Vec<_> = lines[running + 1..].iter().filter_map(|line| {
        let (_, job) = line.split_once(" job start ")?;
        let (kind, root) = job.split_once(' ')?;
        let name = std::path::Path::new(root).file_name()?.to_str()?;
        Some(format!("{kind} {name}"))
    }).take(3).collect();
    assert_eq!(order, ["seed target", "catch-up older1", "catch-up older2"]);
    service.stop(LIMIT);
}
