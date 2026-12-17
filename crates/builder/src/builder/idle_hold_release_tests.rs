// codechi:test zit
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::builder_test_support::{default_key, idle_shared_with, repo};
use super::finish_job::finish_job;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::idle_hold_release::idle_hold_release;
use super::poll_tick::poll_tick;
use super::service_shared::ServiceShared;
use crate::queue::queue_test_support::TestClock;
use crate::registry::{pin_project, register_project, RegisterOptions};
use crate::{JobKind, QueueClock};

mod integration {
    use super::*;

    const TIMEOUT: Option<Duration> = Some(Duration::from_millis(100));

    fn held(root: &str, timeout: Option<Duration>) -> (Arc<ServiceShared>, Arc<TestClock>) {
        let clock = TestClock::at(1000);
        let (shared, _) = idle_shared_with("idle-release", |options| {
            options.clock = clock.clone();
            options.timing.hold_idle_timeout = timeout;
        });
        shared.lock().holds.insert(default_key(root), Hold { phase: HoldPhase::Held, ..Hold::opening(1) });
        (shared, clock)
    }

    #[test]
    fn the_timeout_starts_again_after_the_last_job_finishes() {
        let (shared, clock) = held("/r", TIMEOUT);
        idle_hold_release(&shared, clock.now_ms());
        clock.set(1050);
        {
            let mut state = shared.lock();
            state.queue.enqueue(JobKind::Sync, "/r", None, &[]).unwrap();
            let job = state.queue.lease(crate::Runner::Second).unwrap();
            finish_job(&mut state, &job, Ok(None));
        }
        idle_hold_release(&shared, clock.now_ms());
        clock.set(1149);
        idle_hold_release(&shared, clock.now_ms());
        assert!(shared.lock().holds.contains_key(&default_key("/r")));
        clock.set(1150);
        poll_tick(&shared, Instant::now());
        assert!(shared.lock().holds.is_empty());
    }

    #[test]
    fn queued_and_running_jobs_protect_each_root_they_name() {
        for (running, secondary) in [(false, false), (false, true), (true, false), (true, true)] {
            let (shared, clock) = held("/r", TIMEOUT);
            idle_hold_release(&shared, clock.now_ms());
            {
                let mut state = shared.lock();
                if secondary {
                    state.queue.enqueue_with_also_roots(JobKind::Seed, "/a", None, &[], &["/r".into()]).unwrap();
                } else {
                    state.queue.enqueue(JobKind::Sync, "/r", None, &[]).unwrap();
                }
                if running {
                    state.queue.lease(crate::Runner::Second).unwrap();
                }
            }
            clock.set(1200);
            idle_hold_release(&shared, clock.now_ms());
            assert_eq!(shared.lock().holds[&default_key("/r")].idle_since_ms, None, "{running} {secondary}");
        }
    }

    #[test]
    fn open_holds_and_disabled_timeouts_prevent_release() {
        for (open, timeout) in [(true, TIMEOUT), (false, None)] {
            let (shared, clock) = held("/r", timeout);
            shared.lock().holds.get_mut(&default_key("/r")).unwrap().open = open;
            idle_hold_release(&shared, clock.now_ms());
            clock.set(1_000_000);
            idle_hold_release(&shared, clock.now_ms());
            assert!(shared.lock().holds.contains_key(&default_key("/r")), "{open} {timeout:?}");
        }
    }

    #[test]
    fn a_pin_protects_an_already_idle_root() {
        let root = repo("idle-pinned");
        let path = root.to_str().unwrap();
        let (shared, clock) = held(path, TIMEOUT);
        register_project(&shared.options.state_dir, &root, &RegisterOptions::default()).unwrap();
        idle_hold_release(&shared, clock.now_ms());
        pin_project(&shared.options.state_dir, &root).unwrap();
        clock.set(1_000_000);
        idle_hold_release(&shared, clock.now_ms());
        assert!(shared.lock().holds.contains_key(&default_key(path)));
    }
}
