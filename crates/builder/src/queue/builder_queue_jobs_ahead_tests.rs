use super::queue_test_support::open_queue;
use super::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_leased_job_counts_ahead_of_waiting_jobs_but_has_no_place() {
        let (_dir, _clock, mut queue) = open_queue("jobs-ahead");
        let cold = queue.enqueue(JobKind::ColdBuild, "/a", None, &[]).unwrap();
        let first = queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
        let second = queue.enqueue(JobKind::Sync, "/c", None, &[]).unwrap();
        assert_eq!(queue.lease().unwrap().id, first);
        assert_eq!(queue.jobs_ahead(&first), None);
        assert_eq!(queue.jobs_ahead(&second), Some(1));
        assert_eq!(queue.jobs_ahead(&cold), Some(2));
    }
}
