// codechi:test rit
use std::time::{Duration, Instant};

use super::builder_test_support::{caught_up_or_hang, idle_shared_with, indexed_repo, recorded, repo, LIMIT, LONG};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::release_hold::release_hold;
use super::root_key::root_key;
use super::test_service::TestService;
use super::BuilderService;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;
use super::builder_test_support::default_key;

mod integration {
    use super::*;

    // A seed, a cold build or an abandoned index's discard of the root is under way here.
    #[test]
    fn zit_building_hold_answers_rebuilding_without_queuing_open() {
        let root = indexed_repo("building-hold-repo");
        let (shared, _) = idle_shared_with("building-hold", |options| options.timing.open_wait = Duration::ZERO);
        shared.lock().building.insert(default_key(root_key(&root)));
        assert_eq!(hold_root(&shared, &root, None), HoldResult::Rebuilding);
        let state = shared.lock();
        assert!(state.holds.is_empty(), "no hold is made");
        assert!(state.queue.state().waiting.is_empty(), "no open is queued");
    }

    #[test]
    fn zit_a_hold_released_while_its_open_waits_is_not_held() {
        for (name, building, opened_while_closing, expected) in [
            ("released-opening", false, false, HoldResult::Opening),
            ("released-rebuilding", true, false, HoldResult::Rebuilding),
            ("opened-while-closing", false, true, HoldResult::Opening),
        ] {
            let root = indexed_repo(name);
            let (shared, _) = idle_shared_with(name, |options| options.timing.open_wait = LONG);
            let key = default_key(root_key(&root));
            let (holder, holder_root) = (shared.clone(), root.to_path_buf());
            let waiter = std::thread::spawn(move || hold_root(&holder, &holder_root, None));
            let deadline = Instant::now() + LIMIT;
            let mut state = shared.lock();
            while !state.holds.get(&key).is_some_and(|hold| hold.waiters == 1) {
                assert!(Instant::now() < deadline, "{name}: the holder never waited");
                state = shared.wait(state, deadline.saturating_duration_since(Instant::now()));
            }
            if building {
                state.building.insert(key.clone());
            }
            if opened_while_closing {
                let hold = state.holds.get_mut(&key).unwrap();
                (hold.phase, hold.closed) = (HoldPhase::Held, true);
                drop(state);
                shared.notify();
            } else {
                drop(state);
                release_hold(&shared, &key, false);
            }
            assert_eq!(waiter.join().unwrap(), expected, "{name}");
            let mut state = shared.lock();
            if opened_while_closing {
                state.holds.remove(&key);
            }
            assert!(state.holds.is_empty(), "{name}");
            let waiting: Vec<_> = state.queue.state().waiting.iter().map(|job| (job.kind, job.root.clone())).collect();
            assert_eq!(waiting, [(crate::JobKind::Open, key.root.clone())], "{name}: only the first open is queued");
        }
    }

    #[test]
    fn zit_a_failed_hold_is_replaced_only_when_no_holder_waits_on_it() {
        for (waiters, answer, opens) in [
            (1, HoldResult::Failed("open failed".into()), 0),
            (0, HoldResult::Opening, 1),
        ] {
            let root = indexed_repo("failed-hold-repo");
            let (shared, _) = idle_shared_with("failed-hold", |options| options.timing.open_wait = Duration::ZERO);
            let hold = Hold { phase: HoldPhase::Failed("open failed".into()), waiters, ..Hold::opening(1) };
            shared.lock().holds.insert(default_key(root_key(&root)), hold);
            assert_eq!(hold_root(&shared, &root, None), answer, "waiters {waiters}");
            let state = shared.lock();
            let queued = state.queue.state().waiting.iter().filter(|job| job.kind == crate::JobKind::Open).count();
            assert_eq!(queued, opens, "waiters {waiters}");
        }
    }

    #[test]
    fn rit_an_indexed_root_is_held_once_however_often_it_is_asked() {
        let root = indexed_repo("hold-twice-repo");
        let recorded = recorded("hold-twice", Duration::ZERO);
        let service = TestService(BuilderService::start(recorded.options.clone()).unwrap());
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Opening);
        caught_up_or_hang(&service.shared, &root.to_string_lossy());
        assert_eq!(hold_root(&service.shared, &root.join("src").join(".."), None), HoldResult::Held);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        let opens = recorded.jobs.all().iter().filter(|l| l.contains("job start open")).count();
        assert_eq!(opens, 1, "the second hold answers from the first");
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }

    #[test]
    fn rit_an_open_that_outlasts_the_wait_answers_opening_and_carries_on() {
        let root = indexed_repo("hold-opening-repo");
        let recorded = recorded("hold-opening", Duration::ZERO);
        let service = TestService(BuilderService::start(recorded.options.clone()).unwrap());
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Opening);
        caught_up_or_hang(&service.shared, &root.to_string_lossy());
        let state = service.shared.lock();
        assert_eq!(state.holds.values().next().map(|hold| hold.phase.clone()), Some(HoldPhase::Held));
    }

    #[test]
    fn rit_a_root_with_no_index_fails_and_the_next_hold_tries_again() {
        let root = repo("hold-no-index-repo");
        let recorded = recorded("hold-no-index", LONG);
        let service = TestService(BuilderService::start(recorded.options.clone()).unwrap());
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Failed(format!("{key} has no index")));
        // The failed open notifies its caller before it writes this line (open_job.rs `failed`), so wait for it.
        recorded.logs.wait_until(|lines| lines.iter().any(|l| l == &format!("Could not hold {key}: {key} has no index")));
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Failed(format!("{key} has no index")));
        assert_eq!(recorded.jobs.all().iter().filter(|l| l.contains("job start open")).count(), 2);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    }
}
