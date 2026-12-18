// codechi:test zit
use super::builder_test_support::{service, LONG};
use crate::JobKind;

mod integration {
    use super::*;
    use super::super::builder_test_support::service_with;
    use std::sync::{mpsc, Arc};

    #[test]
    fn a_panicking_start_log_retires_the_runner() {
        let (started, heard) = mpsc::channel();
        let (service, _) = service_with("panic-start-log", |options| {
            options.job_log = Arc::new(move |line| {
                if line.ends_with(" job start recover /panic") {
                    started.send(()).unwrap();
                    panic!("start log failed");
                }
            });
        });
        service.shared.lock().queue.enqueue(JobKind::Recover, "/panic", None, &[]).unwrap();
        service.shared.notify();
        heard.recv_timeout(LONG).unwrap();
        service.stop(LONG);
        let state = service.shared.lock();
        assert!(state.live_runners.is_empty());
        assert_eq!(state.runners_left, 0);
        assert!(state.runner_done);
    }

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
