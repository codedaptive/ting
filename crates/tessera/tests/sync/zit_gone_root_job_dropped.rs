// codechi:test zit

use std::sync::Arc;

use ::builder::{BuilderQueue, JobKind, SystemClock};
use ::shared::test_support::TempDir;

use crate::builder_service_support::in_process;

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
    wire.close();
}
