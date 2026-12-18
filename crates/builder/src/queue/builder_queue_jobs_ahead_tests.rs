// codechi:test zit
mod integration {
    use super::super::queue_test_support::open_queue;
    use crate::JobKind;

    #[test]
    fn zit_reports_position_only_while_waiting() {
        let (_dir, _, mut queue) = open_queue("jobs-ahead");
        let sync = queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
        let cold = queue.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
        assert_eq!(queue.jobs_ahead(&cold), Some(1));
        queue.lease_next().unwrap();
        assert_eq!(queue.jobs_ahead(&sync), None);
        assert_eq!(queue.jobs_ahead(&cold), Some(0));
        queue.complete(&sync).unwrap();
        assert_eq!(queue.jobs_ahead(&cold), Some(0));
    }
}
