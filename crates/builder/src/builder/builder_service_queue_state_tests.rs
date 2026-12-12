// codechi:test rit
use super::builder_test_support::idle_shared;
use super::BuilderService;
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn returns_the_running_job_and_waiting_jobs_in_lease_order_without_changing_them() {
        let (shared, _) = idle_shared("service-queue-state");
        let expected = {
            let mut state = shared.lock();
            state.runners_left = 0;
            state.runner_done = true;
            let running = state.queue.enqueue(JobKind::Sync, "/running", None, &[]).unwrap();
            assert_eq!(state.queue.lease(crate::Runner::Second).unwrap().id, running);
            state.queue.enqueue(JobKind::ColdBuild, "/active", None, &[]).unwrap();
            state.queue.lease(crate::Runner::Main).unwrap();
            state.queue.enqueue(JobKind::MaintainCleanUp, "(maintenance)", None, &[]).unwrap();
            state.queue.enqueue(JobKind::ColdBuild, "/cold", None, &[]).unwrap();
            state.queue.enqueue(JobKind::Sync, "/sync", None, &[]).unwrap();
            state.queue.state()
        };
        let service = BuilderService {
            shared,
            threads: std::sync::Mutex::new(vec![]),
            teardown: std::sync::Mutex::new(None),
            teardown_joined: std::sync::OnceLock::new(),
        };

        assert_eq!(service.queue_state(), expected);
        assert_eq!(service.queue_state(), expected, "observing the queue does not lease or finish a job");
        assert_eq!(expected.running.iter().map(|job| job.root.as_str()).collect::<Vec<_>>(), ["/running", "/active"]);
        assert_eq!(
            expected.waiting.iter().map(|job| job.kind).collect::<Vec<_>>(),
            [JobKind::Sync, JobKind::ColdBuild, JobKind::MaintainCleanUp]
        );
    }
}
