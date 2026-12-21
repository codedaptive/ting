// codechi:test zit

use std::sync::Arc;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderQueue, JobKind, SystemClock};
use ::repo_state::GitVcs;
use ::shared::test_support::TempDir;
use serde_json::json;

use crate::builder_service_support::{in_process, EVENT_HANG_GUARD};
use crate::builder_teardown_support::Fixture;

#[test]
fn zit_gone_plain_root_is_not_registered_as_overlay() {
    let f = Fixture::new("gone-plain-layer-state");
    let rec = f.register(false, None);
    std::fs::remove_dir_all(&f.root).unwrap();

    let (mut wire, _, serving) = in_process(&f.state);
    let reply = wire.request("layerState", json!({"root": rec.root}));
    assert_eq!(reply["ok"], false, "{reply}");
    assert!(reply["error"].as_str().is_some_and(|error| error.contains("is not registered as an overlay")), "{reply}");
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_gone_overlay_open_reports_layer_failure() {
    let f = Fixture::new("gone-overlay-open");
    let rec = register_project_over(&f.state, &f.root, &RegisterOptions {
        base: Some(f.main.to_string_lossy().into_owned()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    }, &GitVcs::default()).unwrap();
    let mut queue = BuilderQueue::open(&f.state, Arc::new(SystemClock)).unwrap();
    queue.enqueue(JobKind::Open, &rec.root, None, &[]).unwrap();
    drop(queue);
    std::fs::remove_dir_all(&f.root).unwrap();

    let (mut wire, jobs, serving) = in_process(&f.state);
    assert!(jobs.wait_for(|lines| lines.iter().any(|line|
        line.ends_with(&format!(" job end open {} failed: {} is gone", rec.root, rec.root)))), "{:?}", jobs.all());
    let deadline = std::time::Instant::now() + EVENT_HANG_GUARD;
    loop {
        let reply = wire.request("queueEmpty", json!({}));
        assert_eq!(reply["ok"], true, "{reply}");
        if reply["result"]["empty"] == true {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "job remains in the queue: {reply}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let reply = wire.request("layerState", json!({"root": rec.root}));
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["state"], "failed", "{reply}");
    assert_eq!(reply["result"]["message"], format!("{} is gone", rec.root), "{reply}");
    assert!(!f.root.exists());
    wire.close();
    serving.join().unwrap();
}

mod zit_ensure_of_gone_folder_fails_naming_it_and_creates_nothing {
    use super::*;

    fn run(kind: Option<ProjectKind>) {
        let f = Fixture::new("ensure-gone-folder");
        let path = match kind {
            Some(ProjectKind::Overlay) => {
                register_project_over(&f.state, &f.root, &RegisterOptions {
                    base: Some(f.main.to_string_lossy().into_owned()),
                    kind: Some(ProjectKind::Overlay),
                    ..Default::default()
                }, &GitVcs::default()).unwrap();
                std::fs::remove_dir_all(&f.root).unwrap();
                f.root.clone()
            }
            Some(ProjectKind::Index) => {
                f.register(false, None);
                std::fs::remove_dir_all(&f.root).unwrap();
                f.root.clone()
            }
            None => f.main.parent().unwrap().join("never-existed"),
        };
        let path_text = path.to_str().unwrap();
        let (mut wire, _, serving) = in_process(&f.state);
        let reply = wire.request("ensure", json!({"projectPath": path_text}));
        assert_eq!(reply["ok"], false, "{reply}");
        assert!(reply["error"].as_str().is_some_and(|error| error.contains(&format!("{path_text} is gone"))), "{reply}");
        assert!(!path.exists(), "{} was created", path.display());
        assert!(!path.join(".ccting").exists(), ".ccting was created at {}", path.display());
        wire.close();
        serving.join().unwrap();
    }

    macro_rules! cases {
        ($($name:ident: $kind:expr),+ $(,)?) => {
            $(#[test] fn $name() { run($kind); })+
        };
    }

    cases! {
        registered_overlay: Some(ProjectKind::Overlay),
        registered_index: Some(ProjectKind::Index),
        never_existed: None,
    }
}

mod zit_index_and_init_of_gone_folder_fail_naming_it {
    use super::*;

    fn run(op: &str) {
        let f = Fixture::new("index-init-gone-folder");
        let rec = f.register(false, None);
        f.index();
        std::fs::remove_dir_all(&f.root).unwrap();

        let (mut wire, _, serving) = in_process(&f.state);
        let reply = wire.request(op, json!({"root": rec.root}));
        assert_eq!(reply["ok"], false, "{reply}");
        assert!(reply["error"].as_str().is_some_and(|error| error.contains(&format!("{} is gone", rec.root))), "{reply}");
        assert!(!f.root.exists(), "{} was created", f.root.display());
        wire.close();
        serving.join().unwrap();
    }

    macro_rules! cases {
        ($($name:ident: $op:expr),+ $(,)?) => {
            $(#[test] fn $name() { run($op); })+
        };
    }

    cases! {
        index: "index",
        init: "init",
    }
}

#[test]
fn zit_reclaimed_jobs_with_gone_root_end_without_starting() {
    let tree = TempDir::new("gone-root-job");
    let state_dir = tree.path.join("state");
    let root = tree.path.join("root");
    std::fs::create_dir_all(&state_dir).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.to_str().unwrap();
    let mut queue = BuilderQueue::open(&state_dir, Arc::new(SystemClock)).unwrap();
    for kind in [JobKind::CatchUp, JobKind::Sync, JobKind::ColdBuild, JobKind::Seed] {
        queue.enqueue(kind, root, None, &[]).unwrap();
    }
    drop(queue);
    std::fs::remove_dir(root).unwrap();

    let (mut wire, jobs, _serving) = in_process(&state_dir);
    let kinds = ["catch-up", "sync", "cold-build", "seed"];
    assert!(jobs.wait_for(|lines| kinds.iter().all(|kind| lines.iter().any(|line|
        line.contains(&format!(" job end {kind} {root} failed: "))))), "{:?}", jobs.all());
    let lines = jobs.all();
    for kind in kinds {
        assert!(!lines.iter().any(|line| line.contains(&format!(" job start {kind} {root}"))), "{lines:?}");
        assert_eq!(lines.iter().filter(|line| line.contains(&format!(" job end {kind} {root} "))
            && line.ends_with(&format!("failed: {root} is gone"))).count(), 1, "{lines:?}");
    }
    let deadline = std::time::Instant::now() + EVENT_HANG_GUARD;
    loop {
        let reply = wire.request("queueEmpty", serde_json::json!({}));
        assert_eq!(reply["ok"], true, "{reply}");
        if reply["result"]["empty"] == true {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "jobs remain in the queue: {reply}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    wire.close();
}

#[cfg(unix)]
#[test]
fn zit_reclaimed_sync_with_dangling_root_starts() {
    let tree = TempDir::new("dangling-root-job");
    let state_dir = tree.path.join("state");
    let target = tree.path.join("target");
    let root = tree.path.join("root");
    std::fs::create_dir_all(&state_dir).unwrap();
    std::fs::create_dir_all(&target).unwrap();
    std::os::unix::fs::symlink(&target, &root).unwrap();
    let root = root.to_str().unwrap();
    let mut queue = BuilderQueue::open(&state_dir, Arc::new(SystemClock)).unwrap();
    queue.enqueue(JobKind::Sync, root, None, &[]).unwrap();
    drop(queue);
    std::fs::remove_dir(&target).unwrap();
    assert!(std::fs::symlink_metadata(root).unwrap().file_type().is_symlink());
    assert!(std::fs::metadata(root).is_err());

    let (mut wire, jobs, _serving) = in_process(&state_dir);
    assert!(jobs.wait_for(|lines| lines.iter().any(|line|
        line.contains(&format!(" job end sync {root} ")))), "{:?}", jobs.all());
    let lines = jobs.all();
    assert!(lines.iter().any(|line| line.ends_with(&format!(" job start sync {root}"))), "{lines:?}");
    assert!(!lines.iter().any(|line| line.contains(" job end ")
        && line.ends_with(&format!("failed: {root} is gone"))), "{lines:?}");
    wire.close();
}
