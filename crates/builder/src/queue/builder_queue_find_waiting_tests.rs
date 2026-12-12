// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, QueuedJob};

#[test]
fn finds_a_waiting_job_in_enqueue_order_never_the_running_one() {
    let (_dir, _clock, mut queue) = open_queue("find-waiting");
    queue.enqueue(JobKind::Open, "/a", None, &[]).unwrap();
    queue.lease(crate::Runner::Second).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/b", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
    let rows: [(&str, fn(&QueuedJob) -> bool, Option<&str>); 4] = [
        ("no match", |job| job.root == "/z", None),
        ("running match skipped", |job| job.root == "/a", None),
        ("waiting match", |job| job.kind == JobKind::Sync, Some(&sync)),
        ("waiting in enqueue order", |job| job.root == "/b", Some(&cold)),
    ];
    for (case, matches, expected) in rows {
        assert_eq!(queue.find_waiting(matches).map(|job| job.id.as_str()), expected, "{case}");
    }
}
