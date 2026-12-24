// codechi:test zit
use super::builder_test_support::{service, LONG};
use crate::JobKind;

mod integration {
    use super::*;
    use super::super::builder_test_support::{indexed_repo, repo, service_with};
    use super::super::hold_key::HoldKey;
    use super::super::layer_state_of::layer_state_of;
    use super::super::service_shared::ServiceShared;
    use super::super::service_state::ServiceState;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use crate::LayerState;
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    fn await_state(shared: &ServiceShared, done: impl Fn(&ServiceState) -> bool) -> bool {
        let deadline = Instant::now() + LONG;
        let mut state = shared.lock();
        while !done(&*state) {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            state = shared.wait(state, left);
        }
        true
    }

    #[test]
    fn a_layer_job_stopped_at_its_deadline_shows_the_stop_as_the_layers_failure() {
        for (kind, stop) in [
            (JobKind::Open, "open job stopped at its deadline of 50 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work"),
            (JobKind::Seed, "seed job stopped at its deadline of 50 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work"),
            (
                JobKind::ColdBuild,
                "cold-build job stopped at its deadline of 50 ms (CCTING_COLD_BUILD_DEADLINE_MS); the next sync finishes its work",
            ),
        ] {
            let root = repo("deadline-layer-root");
            let base = indexed_repo("deadline-layer-base");
            let (release, released) = mpsc::channel::<()>();
            let released = std::sync::Mutex::new(released);
            let (service, _) = service_with("deadline-layer", |options| {
                options.timing.catch_up_deadline = Duration::from_millis(50);
                options.timing.cold_build_deadline = Duration::from_millis(50);
                options.job_log = Arc::new(move |line| {
                    if line.contains(" job start ") {
                        let _ = released.lock().unwrap().recv_timeout(LONG);
                    }
                });
            });
            let layers = {
                let mut threads = service.threads.lock().unwrap();
                let at = threads
                    .iter()
                    .position(|thread| thread.thread().name() == Some("tessera-builder-layers"))
                    .unwrap();
                threads.remove(at)
            };
            layers.join().unwrap();
            let opts = RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some(base.to_string_lossy().into_owned()),
                ..Default::default()
            };
            register_project(&service.shared.options.state_dir, &root, &opts).unwrap();
            let key = HoldKey::of(&root, None);
            let id = service.shared.lock().queue.enqueue(kind, &key.root, None, &[]).unwrap();
            service.shared.notify();
            let stopped = await_state(&service.shared, |state| state.cancelled(&id));
            release.send(()).unwrap();
            let ended = await_state(&service.shared, |state| state.queue.state().running.is_empty());
            assert!(stopped && ended, "{kind:?}");
            assert_eq!(
                layer_state_of(&service.shared, &key.root, None),
                Ok(Some(LayerState::Failed { message: stop.into() })),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn starting_a_new_build_clears_the_previous_layer_failure() {
        for kind in [JobKind::Seed, JobKind::ColdBuild] {
            let (started, heard) = mpsc::channel();
            let (release, released) = mpsc::channel();
            let released = std::sync::Mutex::new(released);
            let (service, _) = service_with("new-build-clears-failure", |options| {
                options.job_log = Arc::new(move |line| {
                    if line.contains(" job start ") {
                        started.send(()).unwrap();
                        let _ = released.lock().unwrap().recv_timeout(LONG);
                    }
                });
            });
            let key = super::super::builder_test_support::default_key("/r");
            {
                let mut state = service.shared.lock();
                state.layer_failures.insert(key.clone(), "previous deadline".into());
                state.queue.enqueue(kind, "/r", None, &[]).unwrap();
            }
            service.shared.notify();
            heard.recv_timeout(LONG).unwrap();
            let still_failed = service.shared.lock().layer_failures.contains_key(&key);
            release.send(()).unwrap();
            service.stop(LONG);
            assert!(!still_failed, "{kind:?}");
        }
    }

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
