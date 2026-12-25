// codechi:test zit
use super::builder_test_support::{service, LONG};
use crate::JobKind;

mod integration {
    use super::*;
    use super::super::builder_test_support::{indexed_repo, repo, service_with};
    use super::super::hold::Hold;
    use super::super::hold_key::HoldKey;
    use super::super::hold_phase::HoldPhase;
    use super::super::layer_state_of::layer_state_of;
    use super::super::service_shared::ServiceShared;
    use super::super::service_state::ServiceState;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use crate::LayerState;
    use super::super::poll_deadlines::poll_deadlines;
    use ::store::location::database_path;
    use ::store::schema::INDEXED_AT_COMMIT_KEY;
    use ::store::Store;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc, OnceLock, Weak};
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
        let open = "open job stopped at its deadline of 50 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work";
        for (kind, held, stop) in [
            (JobKind::Open, false, open),
            (JobKind::Open, true, open),
            (JobKind::Seed, false, "seed job stopped at its deadline of 50 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work"),
            (
                JobKind::ColdBuild,
                false,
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
            let id = {
                let mut state = service.shared.lock();
                if held {
                    let mut hold = Hold::opening(1);
                    hold.phase = HoldPhase::Held;
                    state.holds.insert(key.clone(), hold);
                }
                state.layer_builds_owed.insert(key.clone());
                state.queue.enqueue(kind, &key.root, None, &[]).unwrap()
            };
            service.shared.notify();
            let stopped = await_state(&service.shared, |state| state.cancelled(&id));
            release.send(()).unwrap();
            let ended = await_state(&service.shared, |state| state.queue.state().running.is_empty());
            assert!(stopped && ended, "{kind:?} {held}");
            assert_eq!(
                layer_state_of(&service.shared, &key.root, None),
                Ok(Some(LayerState::Failed { message: stop.into() })),
                "{kind:?} {held}"
            );
            assert!(!service.shared.lock().layer_builds_owed.contains(&key), "{kind:?} {held}");
        }
    }

    #[test]
    fn an_overlay_open_stopped_inside_its_own_work_installs_nothing_and_shows_the_stop_as_the_layers_failure() {
        let stop = "open job stopped at its deadline of 10 minutes (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work";
        for (case, flagged) in [("stop and flag", true), ("stop after the flag check", false)] {
            let root = repo("open-stop-root");
            let base = indexed_repo("open-stop-base");
            Store::open_writer(&database_path(&base)).unwrap().set_metadata(INDEXED_AT_COMMIT_KEY, "c1", 1).unwrap();
            let reach: Arc<OnceLock<Weak<ServiceShared>>> = Arc::new(OnceLock::new());
            let hook = reach.clone();
            let fired = AtomicBool::new(false);
            let (service, _) = service_with("open-stop", |options| {
                options.timing.catch_up_deadline = Duration::from_secs(600);
                options.timing.poll = LONG;
                let inner = options.log.clone();
                options.log = Arc::new(move |line: &str| {
                    inner(line);
                    let watching = line.starts_with("File watcher active for");
                    let Some(shared) = hook.get().and_then(Weak::upgrade).filter(|_| watching) else { return };
                    if fired.swap(true, Ordering::AcqRel) {
                        return;
                    }
                    for clock in shared.lock().job_clocks.values_mut() {
                        if flagged {
                            clock.started_ms = 0;
                        } else {
                            clock.stop = Some(stop.into());
                        }
                    }
                    if flagged {
                        poll_deadlines(&shared);
                    }
                });
            });
            assert!(reach.set(Arc::downgrade(&service.shared)).is_ok(), "{case}");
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
            {
                let mut state = service.shared.lock();
                state.holds.insert(key.clone(), Hold::opening(1));
                state.layer_builds_owed.insert(key.clone());
                state.queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
            }
            service.shared.notify();
            let ended = await_state(&service.shared, |state| {
                state.queue.state().running.is_empty() && !state.layer_builds_owed.contains(&key)
            });
            assert!(ended, "{case}");
            assert_eq!(
                layer_state_of(&service.shared, &key.root, None),
                Ok(Some(LayerState::Failed { message: stop.into() })),
                "{case}"
            );
            let state = service.shared.lock();
            let hold = &state.holds[&key];
            assert!(hold.store.is_none() && hold.phase != HoldPhase::Held, "{case}: {:?}", hold.phase);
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
