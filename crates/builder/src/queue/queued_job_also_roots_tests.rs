// codechi:test zut
use serde_json::json;
use crate::QueuedJob;

// Fork queue.ts:56-61.
#[test]
fn fence_queued_job_defaults_missing_also_roots_and_omits_empty() {
    let job: QueuedJob = serde_json::from_value(json!({"kind":"sync", "root":"/target"})).unwrap();
    assert_eq!(job.also_roots, Vec::<String>::new());
    assert!(serde_json::to_value(job).unwrap().get("also_roots").is_none());
}

// Fork queue.ts:56-61.
#[test]
fn fence_queued_job_preserves_nonempty_also_roots() {
    let job: QueuedJob = serde_json::from_value(json!({
        "kind":"sync", "root":"/target", "also_roots":["/source", "/other"]
    })).unwrap();
    assert_eq!(job.also_roots, ["/source", "/other"]);
    assert_eq!(serde_json::to_value(job).unwrap()["also_roots"], json!(["/source", "/other"]));
}
