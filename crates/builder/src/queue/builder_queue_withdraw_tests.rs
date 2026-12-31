mod integration {
    use super::super::queue_test_support::open_queue;
    use super::super::{BuilderQueue, JobKind};

    #[test]
    fn only_the_withdrawn_waiting_job_stays_gone_on_reopen() {
        let (dir, clock, mut queue) = open_queue("withdraw-layer");
        let running = queue.enqueue(JobKind::Open, "/running", None, &[]).unwrap();
        queue.lease_next().unwrap();
        let withdrawn = queue.enqueue(JobKind::Open, "/layer", None, &[]).unwrap();
        let kept = queue.enqueue(JobKind::Open, "/layer", Some("alt"), &[]).unwrap();
        queue.withdraw(&withdrawn).unwrap();
        assert_eq!(queue.state().running[0].id, running);
        assert_eq!(queue.state().waiting[0].id, kept);
        drop(queue);

        let reopened = BuilderQueue::open(&dir, clock).unwrap();
        let pending: Vec<_> = reopened.state().waiting.into_iter().map(|job| job.id).collect();
        assert_eq!(pending, [running, kept]);
    }
}
