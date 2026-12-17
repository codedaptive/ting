// codechi:test zit
mod integration {
    use super::super::queue_test_support::open_queue;
    use crate::{BuildSize, BuilderQueueError, JobKind};

    #[test]
    fn stores_each_cold_build_separately_until_closed() {
        let (_dir, _, mut queue) = open_queue("enqueue-cold");
        let first = queue.enqueue(JobKind::ColdBuild, "/r", None, &[]).unwrap();
        let second = queue.enqueue_cold_build("/r", None, BuildSize::Large).unwrap();
        let third = queue.enqueue_cold_build("/r", Some("alt"), BuildSize::Small).unwrap();
        assert_ne!(first, second);
        let jobs = queue.state().waiting;
        assert_eq!(jobs.len(), 3);
        for (job, (id, size, folder)) in jobs.iter().zip([
            (first, BuildSize::Large, None),
            (second, BuildSize::Large, None),
            (third, BuildSize::Small, Some("alt")),
        ]) {
            assert_eq!(job.id, id);
            assert_eq!((job.kind, job.size, job.folder.as_deref()), (JobKind::ColdBuild, size, folder));
        }
        queue.close();
        assert_eq!(queue.enqueue_cold_build("/r", None, BuildSize::Small), Err(BuilderQueueError::Stopping));
    }
}
