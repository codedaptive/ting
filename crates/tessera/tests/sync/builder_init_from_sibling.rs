// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

use ::builder::{BuilderRequest, BuilderService, InitAnswer, JobKind};
use ::store::location::{database_path, index_dir, GITIGNORE_CONTENT};
use ::store::{IndexCompletion, Store};
use serde_json::json;

use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{in_process, in_process_with, options as service_options, JobLines};
use crate::support::{git, temp_tree, write, TempTree};

fn worktrees(name: &str) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    write(&source, "file.rs", "pub fn original() {}\n");
    git(&source, &["init", "-q"]);
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap()]);
    (tree, source, target)
}

fn built(reply: serde_json::Value) -> ::builder::BuildAnswer {
    assert_eq!(reply["ok"], true, "{reply}");
    let answer: InitAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected Built: {answer:?}");
    };
    assert!(!schemaless_rebuilt);
    assert!(build.success);
    build
}

fn assert_job(jobs: &JobLines, root: &Path, expected: &str, forbidden: &str) {
    let root = root.to_str().unwrap();
    let lines = jobs.all();
    assert!(lines.iter().any(|line| line.ends_with(&format!(" job start {expected} {root}"))), "{lines:?}");
    assert!(!lines.iter().any(|line| line.ends_with(&format!(" job start {forbidden} {root}"))), "{lines:?}");
}

#[test]
fn zit_init_seeds_finished_sibling_and_waits_for_catch_up() {
    let (tree, source, target) = worktrees("init-seed-finished");
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    built(wire.request("init", json!({"root": source.to_str().unwrap()})));
    assert_eq!(Store::open_reader(&database_path(&source)).unwrap().own_completion().unwrap(), IndexCompletion::Complete);
    write(&target, "file.rs", "pub fn changed_in_target() {}\n");

    let build = built(wire.request("init", json!({"root": target.to_str().unwrap()})));
    assert_job(&jobs, &target, "seed", "cold-build");
    let store = Store::open_reader(&database_path(&target)).unwrap();
    let counts = store.counts().unwrap();
    assert_eq!((build.files_indexed, build.nodes_created, build.edges_created), (counts.files, counts.nodes, counts.edges));
    assert!(!store.nodes_by_name("changed_in_target").unwrap().is_empty());
    assert!(store.nodes_by_name("original").unwrap().is_empty());
    assert!(index_dir(&target).is_dir());
    assert_eq!(std::fs::read_to_string(index_dir(&target).join(".gitignore")).unwrap(), GITIGNORE_CONTENT);
    wire.close();
    serving.join().unwrap();
}

fn cold_init_case(incomplete: bool) {
    let (tree, source, target) = worktrees(if incomplete { "init-incomplete-sibling" } else { "init-no-indexed-sibling" });
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    if incomplete {
        built(wire.request("init", json!({"root": source.to_str().unwrap()})));
        wire.request("release", json!({"root": source.to_str().unwrap()}));
        let store = Store::open_writer(&database_path(&source)).unwrap();
        store.begin_index_job(1).unwrap();
        assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete);
        store.close().unwrap();
    }
    let build = built(wire.request("init", json!({"root": target.to_str().unwrap()})));
    assert_eq!(build.files_indexed, 1);
    assert_job(&jobs, &target, "cold-build", "seed");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_init_cold_builds_with_incomplete_sibling() {
    cold_init_case(true);
}

#[test]
fn zit_init_cold_builds_without_indexed_sibling() {
    cold_init_case(false);
}

#[test]
fn zit_index_remains_a_full_build_with_finished_sibling() {
    let (tree, source, target) = worktrees("index-with-sibling");
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    built(wire.request("init", json!({"root": source.to_str().unwrap()})));
    built(wire.request("init", json!({"root": target.to_str().unwrap()})));
    let before = jobs.all().len();
    let reply = wire.request("index", json!({"root": target.to_str().unwrap(), "quiet": false}));
    assert_eq!(reply["ok"], true, "{reply}");
    let build: ::builder::BuildAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
    assert!(build.success);
    let lines = jobs.all();
    let target = target.to_str().unwrap();
    assert!(lines[before..].iter().any(|line| line.ends_with(&format!(" job start cold-build {target}"))), "{lines:?}");
    assert!(!lines[before..].iter().any(|line| line.ends_with(&format!(" job start seed {target}"))), "{lines:?}");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_queued_init_reports_place_before_answer() {
    let (tree, first, waiting) = worktrees("init-queued-place");
    let first = std::fs::canonicalize(first).unwrap().to_string_lossy().into_owned();
    let waiting = std::fs::canonicalize(waiting).unwrap().to_string_lossy().into_owned();
    let (send, messages) = mpsc::channel();
    let mut options = service_options(&tree.root.join("state"), send, Arc::new(JobLines::default()));
    let env = options.env.clone();
    options.env = Arc::new(move |name| if name == "CCTING_LAYER_JOBS" { Some("1".into()) } else { env(name) });
    let (entered, at_gate) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let start = format!(" job start cold-build {first}");
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&start) {
            entered.send(()).unwrap();
            let _ = released.lock().unwrap().recv_timeout(LIMIT);
        }
    });
    let service = BuilderService::start(options).unwrap();
    std::thread::scope(|scope| {
        let release = release;
        let service_ref = &service;
        let root = first.clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::Init { id: 1, root, folder: None }));
        at_gate.recv_timeout(LIMIT).unwrap();
        let service_ref = &service;
        let root = waiting.clone();
        scope.spawn(move || service_ref.handle(BuilderRequest::Init { id: 2, root, folder: None }));
        loop {
            let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap();
            if value["op"] == "queued" && value["request"] == 2 {
                assert_eq!(value["jobsAhead"], 0);
                break;
            }
        }
        service.handle(BuilderRequest::QueuePlace { id: 3, root: waiting.clone(), folder: None, ask: false });
        loop {
            let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap();
            if value["id"] == 3 {
                assert_eq!(value["result"], json!({"place": "queued", "jobsAhead": 0, "coldBuildsAhead": 0}));
                break;
            }
        }
        release.send(()).unwrap();
    });
    service.stop(LIMIT);
}

#[cfg(unix)]
#[test]
fn zit_init_reports_failed_hold_after_seed() {
    use std::os::unix::fs::PermissionsExt;

    let (tree, source, target) = worktrees("init-seed-failed-hold");
    let db = database_path(&target);
    let target_end = format!(" job end seed {} ok", target.display());
    let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
        let forward = options.job_log.clone();
        let db = db.clone();
        options.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&target_end) {
                std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o444)).unwrap();
            }
        });
    });
    built(wire.request("init", json!({"root": source.to_str().unwrap()})));
    let reply = wire.request("init", json!({"root": target.to_str().unwrap()}));
    std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o644)).unwrap();
    wire.close();
    serving.join().unwrap();
    assert_job(&jobs, &target, "seed", "cold-build");
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(reply["errorName"], "Error", "{reply}");
}

#[test]
fn zit_queued_index_pushes_place_but_queue_place_is_not_queued() {
    let (tree, first, target) = worktrees("index-queued-place");
    crate::builder_process_support::index(&first);
    let store = Store::open_writer(&database_path(&target)).unwrap();
    ::index::index_repo(&target, &store, &::index::IndexOptions::default(), &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
    let first = first.to_str().unwrap().to_owned();
    let target = target.to_str().unwrap().to_owned();
    let (to_wire, messages) = mpsc::channel();
    let mut options = service_options(&tree.root.join("state"), to_wire, Arc::new(JobLines::default()));
    let env = options.env.clone();
    options.env = Arc::new(move |name| if name == "CCTING_LAYER_JOBS" { Some("1".into()) } else { env(name) });
    let (entered, at_gate) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let gate_line = format!(" job start cold-build {first}");
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&gate_line) {
            entered.send(()).unwrap();
            let _ = released.lock().unwrap().recv_timeout(LIMIT);
        }
    });
    let service = BuilderService::start(options).unwrap();
    service.handle(BuilderRequest::Ensure { id: 4, project_path: target.clone(), anchor_root: None, folder: None });
    service.handle(BuilderRequest::CaughtUp { id: 5, root: target.clone(), folder: None });
    std::thread::scope(|scope| {
        let service_ref = &service;
        scope.spawn(move || service_ref.handle(BuilderRequest::Index { id: 1, root: first, folder: None, quiet: false }));
        at_gate.recv_timeout(LIMIT).unwrap();
        let service = &service;
        let root = target.clone();
        scope.spawn(move || service.handle(BuilderRequest::Index { id: 2, root, folder: None, quiet: false }));
        let deadline = Instant::now() + LIMIT;
        loop {
            let state = service.queue_state();
            if state.waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == target) {
                break;
            }
            assert!(Instant::now() < deadline, "index rebuild never entered the queue: {state:?}");
            std::thread::yield_now();
        }
        service.handle(BuilderRequest::QueuePlace { id: 3, root: target.clone(), folder: None, ask: false });
        release.send(()).unwrap();
    });
    let mut seen = Vec::<serde_json::Value>::new();
    while !seen.iter().any(|message| message["id"] == 2) {
        seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
    }
    service.stop(LIMIT);
    let place = seen.iter().find(|message| message["id"] == 3).unwrap();
    assert_eq!(place["result"], json!({"place": "notQueued"}), "{seen:?}");
    let queued: Vec<_> = seen.iter().filter(|message| message["op"] == "queued" && message["request"] == 2).collect();
    assert_eq!(queued, [&json!({"op": "queued", "request": 2, "jobsAhead": 0})], "{seen:?}");
    assert_eq!(seen.iter().find(|message| message["id"] == 2).unwrap()["ok"], true);
}

fn three_worktrees(name: &str) -> (TempTree, PathBuf, PathBuf, PathBuf) {
    let (tree, first, target) = worktrees(name);
    let extra = tree.root.join("extra");
    git(&first, &["worktree", "add", "-q", "--detach", extra.to_str().unwrap()]);
    (tree, first, target, extra)
}

#[test]
fn zit_queued_index_pushes_each_changed_place() {
    let (tree, first, target, middle) = three_worktrees("index-changing-place");
    for root in [&first, &middle, &target] {
        crate::builder_process_support::index(root);
    }
    let first = first.to_str().unwrap().to_owned();
    let middle = middle.to_str().unwrap().to_owned();
    let target = target.to_str().unwrap().to_owned();
    let blockers = ["blocker-one", "blocker-two"].map(|name| {
        let root = tree.root.join(name);
        write(&root, "file.rs", "pub fn blocker() {}\n");
        std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
    });
    let (to_wire, messages) = mpsc::channel();
    let mut options = service_options(&tree.root.join("state"), to_wire, Arc::new(JobLines::default()));
    let env = options.env.clone();
    options.env = Arc::new(move |name| if name == "CCTING_LAYER_JOBS" { Some("1".into()) } else { env(name) });
    let (entered, at_gate) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let (blocker_entered, blockers_at_gate) = mpsc::channel();
    let (release_blockers, blockers_released) = mpsc::channel::<()>();
    let blockers_released = Mutex::new(blockers_released);
    let blocker_lines = blockers.each_ref().map(|root| format!(" job start cold-build {root}"));
    let gate_lines = [format!(" job start cold-build {first}"), format!(" job start cold-build {middle}")];
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line| {
        forward(line);
        if gate_lines.iter().any(|gate| line.ends_with(gate)) {
            entered.send(()).unwrap();
            let _ = released.lock().unwrap().recv_timeout(LIMIT);
        } else if blocker_lines.iter().any(|gate| line.ends_with(gate)) {
            blocker_entered.send(()).unwrap();
            let _ = blockers_released.lock().unwrap().recv_timeout(LIMIT);
        }
    });
    let service = BuilderService::start(options).unwrap();
    service.handle(BuilderRequest::Ensure { id: 4, project_path: target.clone(), anchor_root: None, folder: None });
    service.handle(BuilderRequest::CaughtUp { id: 5, root: target.clone(), folder: None });
    let mut seen = Vec::<serde_json::Value>::new();
    std::thread::scope(|scope| {
        let service = &service;
        scope.spawn(move || service.handle(BuilderRequest::Index { id: 1, root: first, folder: None, quiet: false }));
        at_gate.recv_timeout(LIMIT).unwrap();
        for (id, root) in [(7, blockers[0].clone()), (8, blockers[1].clone())] {
            scope.spawn(move || service.handle(BuilderRequest::Init { id, root, folder: None }));
            blockers_at_gate.recv_timeout(LIMIT).unwrap();
        }
        for (id, root) in [(6, middle), (2, target)] {
            scope.spawn(move || service.handle(BuilderRequest::Index { id, root, folder: None, quiet: false }));
            while !seen.iter().any(|message| message["op"] == "queued" && message["request"] == id) {
                seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
            }
        }
        release.send(()).unwrap();
        at_gate.recv_timeout(LIMIT).unwrap();
        while !seen.iter().any(|message| message["op"] == "queued" && message["request"] == 2 && message["jobsAhead"] == 0) {
            seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
        }
        release.send(()).unwrap();
        release_blockers.send(()).unwrap();
        release_blockers.send(()).unwrap();
    });
    while !seen.iter().any(|message| message["id"] == 2) {
        seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
    }
    service.stop(LIMIT);
    let places: Vec<_> = seen.iter().filter(|message| message["op"] == "queued" && message["request"] == 2)
        .map(|message| message["jobsAhead"].clone()).collect();
    assert_eq!(places, [json!(1), json!(0)], "{seen:?}");
    assert_eq!(seen.iter().find(|message| message["id"] == 2).unwrap()["ok"], true);
}

#[test]
fn zit_joining_queued_init_gets_one_place_and_the_build_failure() {
    let (tree, first, target, later) = three_worktrees("init-join-queued-failure");
    let first = first.to_str().unwrap().to_owned();
    let target_name = target.to_str().unwrap().to_owned();
    let later = later.to_str().unwrap().to_owned();
    let (to_wire, messages) = mpsc::channel();
    let mut options = service_options(&tree.root.join("state"), to_wire, Arc::new(JobLines::default()));
    let env = options.env.clone();
    options.env = Arc::new(move |name| if name == "CCTING_LAYER_JOBS" { Some("1".into()) } else { env(name) });
    let (entered, at_gate) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let gate_line = format!(" job start cold-build {first}");
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line| {
        forward(line);
        if line.ends_with(&gate_line) {
            entered.send(()).unwrap();
            let _ = released.lock().unwrap().recv_timeout(LIMIT);
        }
    });
    let service = BuilderService::start(options).unwrap();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: first, anchor_root: None, folder: None });
    at_gate.recv_timeout(LIMIT).unwrap();
    let mut seen = Vec::<serde_json::Value>::new();
    std::thread::scope(|scope| {
        let root = target_name.clone();
        let service = &service;
        scope.spawn(move || service.handle(BuilderRequest::Init { id: 2, root, folder: None }));
        while !seen.iter().any(|message| message["op"] == "queued" && message["request"] == 2) {
            seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
        }
        let root = target_name.clone();
        scope.spawn(move || service.handle(BuilderRequest::Init { id: 3, root, folder: None }));
        while !seen.iter().any(|message| message["op"] == "queued" && message["request"] == 3) {
            seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
        }
        scope.spawn(move || service.handle(BuilderRequest::Init { id: 4, root: later, folder: None }));
        while !seen.iter().any(|message| message["op"] == "queued" && message["request"] == 4) {
            seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
        }
        std::fs::remove_dir_all(&target).unwrap();
        std::fs::write(&target, "not a directory").unwrap();
        release.send(()).unwrap();
        while ![2, 3, 4].iter().all(|id| seen.iter().any(|message| message["id"] == *id)) {
            seen.push(serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap());
        }
    });
    service.stop(LIMIT);
    let queued: Vec<_> = seen.iter().filter(|message| message["op"] == "queued" && message["request"] == 3).collect();
    assert_eq!(queued, [&json!({"op": "queued", "request": 3, "jobsAhead": 0})], "{seen:?}");
    let original = seen.iter().find(|message| message["id"] == 2).unwrap();
    let joiner = seen.iter().find(|message| message["id"] == 3).unwrap();
    assert_eq!(original["ok"], false, "{seen:?}");
    assert_eq!(joiner["ok"], false, "{seen:?}");
    assert!(original["error"].as_str().unwrap().starts_with("could not take rebuild.pid:"), "{seen:?}");
    assert_eq!(joiner["error"], original["error"], "{seen:?}");
}
