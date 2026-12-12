// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, QueuedJob};

#[test]
fn finds_the_running_job_then_the_waiting_ones_in_enqueue_order() {
    let (_dir, _clock, mut queue) = open_queue("find-queued");
    let running = queue.enqueue(JobKind::Open, "/a", None, &[]).unwrap();
    queue.lease(crate::Runner::Second).unwrap();
    let other = queue.enqueue(JobKind::ColdBuild, "/c", None, &[]).unwrap();
    queue.lease(crate::Runner::Main).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/b", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
    let rows: [(&str, fn(&QueuedJob) -> bool, Option<&str>); 6] = [
        ("second lease before waiting", |job| job.kind == JobKind::ColdBuild, Some(&other)),
        ("no match", |job| job.root == "/z", None),
        ("running match", |job| job.root == "/a", Some(&running)),
        ("waiting match", |job| job.kind == JobKind::Sync, Some(&sync)),
        ("running before waiting", |_| true, Some(&running)),
        ("waiting in enqueue order", |job| job.root == "/b", Some(&cold)),
    ];
    for (case, matches, expected) in rows {
        assert_eq!(queue.find_queued(matches).map(|job| job.id.as_str()), expected, "{case}");
    }
}
