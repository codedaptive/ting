// codechi:test zit
use super::queue_test_support::open_queue;
use super::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_idle_only_when_no_job_remains() {
        let (_dir, _clock, mut queue) = open_queue("is-idle");
        let fresh = queue.is_idle();
        let id = queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
        let waiting = queue.is_idle();
        queue.lease(crate::Runner::Second).unwrap();
        let running = queue.is_idle();
        queue.complete(&id).unwrap();
        let completed = queue.is_idle();
        queue.fail_submit_at = Some(queue.submits + 1);
        assert!(queue.enqueue(JobKind::Open, "/b", None, &[]).is_err());

        for (name, idle, expected) in [
            ("fresh", fresh, true),
            ("waiting", waiting, false),
            ("running", running, false),
            ("completed", completed, true),
            ("unclaimed", queue.is_idle(), false),
        ] {
            assert_eq!(idle, expected, "{name}");
        }
    }
}
