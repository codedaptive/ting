// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Runner};

#[test]
fn admission_counts_running_jobs_and_never_leases_maintenance_beside_them() {
    let (_dir, _, mut queue) = open_queue("lease-beside");
    for root in ["/a", "/b", "/c"] {
        queue.enqueue(JobKind::ColdBuild, root, None, &[]).unwrap();
    }
    queue.enqueue(JobKind::MaintainTruncateWal, "/d", None, &[]).unwrap();
    queue.lease(Runner::Main).unwrap();
    assert!(queue.lease_beside(Runner::Main, |_| false).is_none());
    for expected in [1, 2] {
        let mut seen = None;
        let leased = queue.lease_beside(Runner::Main, |running| {
            seen = Some(running);
            true
        });
        assert_eq!(seen, Some(expected));
        assert_eq!(leased.unwrap().kind, JobKind::ColdBuild);
    }
    assert!(queue.lease_beside(Runner::Main, |_| true).is_none());
}
