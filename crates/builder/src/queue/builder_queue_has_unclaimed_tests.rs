// codechi:test zit
use super::queue_test_support::open_queue;
use super::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_unclaimed_only_between_a_failed_claim_and_the_next_intake() {
        let (_dir, _clock, mut queue) = open_queue("has-unclaimed");
        let fresh = queue.has_unclaimed();
        queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
        let claimed = queue.has_unclaimed();
        queue.fail_submit_at = Some(queue.submits + 1);
        assert!(queue.enqueue(JobKind::Open, "/b", None, &[]).is_err());
        let failed_claim = queue.has_unclaimed();
        queue.lease_next();
        let taken_in = queue.has_unclaimed();

        for (name, unclaimed, expected) in [
            ("fresh", fresh, false),
            ("claimed", claimed, false),
            ("failed claim", failed_claim, true),
            ("taken in", taken_in, false),
        ] {
            assert_eq!(unclaimed, expected, "{name}");
        }
    }
}
