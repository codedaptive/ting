// codechi:test zit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use ::store::location::database_path;

use crate::builder_service_support::in_process_with;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_failed_git_root_requeues_only_on_a_caller_open() {
    let tree = temp_tree("failed-git-root-requeue");
    let repo = tree.root.join("repo");
    write(&repo, "a.rs", "pub fn marker() {}\n");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "initial"]);
    let root = repo.to_str().unwrap();
    let db = database_path(&repo);
    std::fs::write(db.parent().unwrap(), b"not an index directory").unwrap();
    let start = format!(" job start cold-build {root}");
    let starts = Arc::new(AtomicUsize::new(0));
    let seen = starts.clone();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
        options.timing.open_wait = Duration::ZERO;
        options.timing.poll = Duration::from_millis(20);
        let forward = options.job_log.clone();
        options.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&start) && seen.fetch_add(1, Ordering::SeqCst) == 1 {
                let _ = released.lock().unwrap().recv_timeout(Duration::from_secs(600));
            }
        });
    });
    let first = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(first["result"]["kind"], "building", "{first}");
    assert!(jobs.wait_for(|lines| lines.iter().any(|line|
        line.contains(&format!(" job end cold-build {root} failed:")))), "{:?}", jobs.all());
    std::fs::remove_file(db.parent().unwrap()).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(starts.load(Ordering::SeqCst), 1, "{:?}", jobs.all());
    let retry = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(retry["result"]["kind"], "building", "{retry}");
    let retried = jobs.wait_for(|lines| lines.iter().filter(|line|
        line.ends_with(&format!(" job start cold-build {root}"))).count() == 2);
    let repeated = wire.request("ensure", json!({"projectPath": root}));
    let place = wire.request("queuePlace", json!({"root": root, "ask": false}));
    let count = starts.load(Ordering::SeqCst);
    release.send(()).unwrap();
    assert!(retried, "{:?}", jobs.all());
    assert_eq!(repeated["result"]["kind"], "building", "{repeated}");
    assert_ne!(place["result"]["place"], "notQueued", "{place}");
    assert_eq!(count, 2, "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_unsafe_git_root_keeps_the_admission_refusal() {
    let mut failed = Vec::new();
    for git_root in [false, true] {
        let result = std::panic::catch_unwind(|| {
        let tree = temp_tree("unsafe-root-refusal");
        let root = tree.root.join("home");
        write(&root, "a.rs", "pub fn marker() {}\n");
        if git_root {
            git(&root, &["init", "-q", "-b", "main"]);
            git(&root, &["add", "."]);
            git(&root, &["commit", "-q", "-m", "initial"]);
        }
        let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(root.clone());
        });
        let root_text = root.to_str().unwrap();
        let reply = wire.request("ensure", json!({"projectPath": root_text}));
        assert_eq!(reply["result"], json!({"kind": "none", "unbuilt": {
            "root": root_text, "unsafe": "your home directory"
        }}), "git={git_root}: {reply}");
        assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
        wire.close();
        serving.join().unwrap();
        });
        if result.is_err() {
            eprintln!("FAIL: git={git_root}");
            failed.push(git_root);
        } else {
            eprintln!("PASS: git={git_root}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
