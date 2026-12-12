// codechi:test zit
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use super::builder_test_support::{indexed_repo, recorded, service, LONG};
use super::hold_root::hold_root;
use super::BuilderService;

mod integration {
    use super::*;

    #[test]
    fn before_stop_there_is_no_teardown_to_await() {
        let (service, _) = service("await-before-stop");
        assert_eq!(service.await_teardown(LONG), None);
    }

    #[test]
    fn after_idle_stop_teardown_joins_runner_and_poller() {
        let (service, _) = service("await-idle-stop");
        service.stop(LONG);
        assert_eq!(service.await_teardown(LONG), Some(3));
    }

    #[test]
    fn repeated_await_returns_the_same_join_count() {
        let (service, _) = service("await-repeat");
        service.stop(LONG);
        assert_eq!(service.await_teardown(LONG), Some(3));
        assert_eq!(service.await_teardown(LONG), Some(3));
    }

    #[test]
    fn rit_zero_grace_with_busy_runner_joins_only_the_poller() {
        let root = indexed_repo("await-busy-root");
        let mut recorded = recorded("await-busy", LONG);
        let original = recorded.options.watch_options.clone();
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        recorded.options.watch_options = Arc::new(move || {
            entered.send(()).unwrap();
            blocked.lock().unwrap().recv_timeout(LONG).unwrap();
            original()
        });
        let service = BuilderService::start(recorded.options.clone()).unwrap();
        let shared = service.shared.clone();
        let path = root.to_path_buf();
        let opening = std::thread::spawn(move || hold_root(&shared, &path, None));
        heard.recv_timeout(LONG).unwrap();
        service.stop(Duration::ZERO);
        let joined = service.await_teardown(LONG);
        release.send(()).unwrap();
        opening.join().unwrap();
        let deadline = std::time::Instant::now() + LONG;
        let mut state = service.shared.lock();
        while !state.runner_done {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            assert!(!left.is_zero(), "hang guard: the runner did not finish after release");
            state = service.shared.wait(state, left);
        }
        drop(state);
        assert_eq!(joined, Some(1), "only the poller was joined while the runner was busy");
    }
}
