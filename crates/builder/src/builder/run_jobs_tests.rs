// codechi:test zit
use super::builder_test_support::{service, LONG};
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn each_job_is_logged_as_it_starts_and_ends_and_finished_in_the_queue() {
        let (service, recorded) = service("run-jobs");
        {
            let mut state = service.shared.lock();
            state.queue.enqueue(JobKind::Recover, "/r", None, &[]).unwrap();
            state.queue.enqueue(JobKind::Open, "/r", None, &[]).unwrap();
        }
        service.shared.notify();
        assert!(recorded.jobs.wait_for_within(LONG, |lines| lines.len() == 4));
        let lines = recorded.jobs.all();
        let tails: Vec<&str> = lines.iter().map(|l| l.split_once(' ').unwrap().1).collect();
        assert_eq!(
            tails,
            [
                "job start recover /r",
                "job end recover /r failed: recover jobs are not available yet",
                "job start open /r",
                "job end open /r ok",
            ]
        );
        let deadline = std::time::Instant::now() + LONG;
        let mut state = service.shared.lock();
        while !state.queue.state().running.is_empty() {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            assert!(!left.is_zero(), "job did not finish after logging its end");
            state = service.shared.wait(state, left);
        }
        assert!(state.queue.state().waiting.is_empty());
    }
}
