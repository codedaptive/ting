// codechi:test zit
mod integration {
    use super::super::queue_test_support::open_queue;
    use crate::{BuildSize, JobKind, Runner};

    #[test]
    fn zit_reports_position_only_while_waiting() {
        let (_dir, _, mut queue) = open_queue("jobs-ahead");
        let small = queue.enqueue_cold_build("/a", None, BuildSize::Small).unwrap();
        let sync = queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
        assert_eq!(queue.jobs_ahead(&small), Some(1));
        queue.lease(Runner::Second).unwrap();
        assert_eq!(queue.jobs_ahead(&sync), None);
        assert_eq!(queue.jobs_ahead(&small), Some(1));
        queue.complete(&sync).unwrap();
        assert_eq!(queue.jobs_ahead(&small), Some(0));
    }
}
