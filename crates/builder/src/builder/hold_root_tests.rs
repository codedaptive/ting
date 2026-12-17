// codechi:test rit
use std::time::Duration;

use super::builder_test_support::{caught_up_or_hang, idle_shared_with, indexed_repo, recorded, repo, LONG};
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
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
