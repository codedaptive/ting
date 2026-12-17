// codechi:test zit
use queuekit::QueueBackend;

use super::queue_test_support::open_queue;
use super::JobKind;

// Fork queue.ts:99-109: the job keeps its other roots, canonical, in the queue file too.
#[test]
fn fence_enqueue_keeps_canonical_also_roots() {
    let (dir, _clock, mut queue) = open_queue("fence-also-roots");
    let real = std::fs::canonicalize(&*dir).unwrap().to_string_lossy().into_owned();
    let spelled = dir.join("sub").join("..").to_string_lossy().into_owned();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    let id = queue.enqueue_with_also_roots(JobKind::Seed, "/target", None, &[], &[spelled]).unwrap();
    let waiting = queue.state().waiting;
    assert_eq!(waiting.len(), 1);
    assert_eq!((waiting[0].id.as_str(), waiting[0].root.as_str()), (id.as_str(), "/target"));
    assert_eq!(waiting[0].also_roots, [real.clone()]);
    let row = &queue.kit.backend().in_flight().unwrap()[0];
    let payload: serde_json::Value = serde_json::from_slice(&row.payload).unwrap();
    assert_eq!(payload["also_roots"], serde_json::json!([real]));
}

// Fork queue.ts:99-109: enqueue is the same call with no other roots.
#[test]
fn fence_enqueue_has_no_also_roots() {
    let (_dir, _clock, mut queue) = open_queue("fence-no-also-roots");
    queue.enqueue(JobKind::Sync, "/r", None, &[]).unwrap();
    assert_eq!(queue.state().waiting[0].also_roots, Vec::<String>::new());
}

// Fork queue.ts:100: a closed queue refuses before writing.
#[test]
fn fence_enqueue_with_also_roots_refuses_on_a_closed_queue() {
    let (_dir, _clock, mut queue) = open_queue("fence-also-roots-closed");
    queue.close();
    let refused = queue.enqueue_with_also_roots(JobKind::Seed, "/target", None, &[], &["/source".into()]);
    assert_eq!(refused, Err(super::BuilderQueueError::Stopping));
    assert!(queue.state().waiting.is_empty());
}
