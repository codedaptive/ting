// codechi:test rit
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::builder_test_support::{caught_up_or_hang, fast_watch_with_rearm_clock, finish_or_hang, indexed_repo, recorded, repo, service_with, Recorder, HANG};
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::builder_test_support::default_key;

#[test]
fn the_state_folder_is_owned_by_the_last_options_clone_not_the_fixture_stack_frame() {
    let (path, options) = {
        let fixture = recorded("cleanup-state-owner", Duration::from_secs(1));
        (fixture.options.state_dir.clone(), fixture.options.clone())
    };
    let _cleanup = ::shared::test_support::TempDir { path: path.clone() };
    assert!(path.is_dir(), "service options must keep their state folder alive");
    drop(options);
    assert!(!path.exists(), "the last options clone must remove its state folder");
}

#[test]
fn fast_watch_options_share_the_supplied_rearm_clock() {
    let mut fixture = recorded("fast-watch-rearm-clock", Duration::ZERO);
    let clock = Arc::new(Mutex::new(Instant::now()));
    let held_clock = clock.clone();
    fast_watch_with_rearm_clock(&mut fixture.options, Arc::new(move || *held_clock.lock().unwrap()));
    let options = (fixture.options.watch_options)();
    let cloned = options.clone();
    assert_eq!(options.watch.debounce, Duration::from_millis(10));
    assert_eq!((options.rearm_clock)(), *clock.lock().unwrap());
    *clock.lock().unwrap() += Duration::from_secs(31);
    assert_eq!((options.rearm_clock)(), *clock.lock().unwrap());
    assert_eq!((cloned.rearm_clock)(), *clock.lock().unwrap());
    assert_eq!(((fixture.options.watch_options)().rearm_clock)(), *clock.lock().unwrap());
}

#[test]
fn rit_repository_helpers_return_owning_guards() {
    for root in [repo("cleanup-repo-owner"), indexed_repo("cleanup-indexed-owner")] {
        let path = root.to_path_buf();
        let _cleanup = ::shared::test_support::TempDir { path: path.clone() };
        assert!(root.join("src/a.rs").is_file(), "the helper must not drop its guard before returning");
        drop(root);
        assert!(!path.exists());
    }
}

mod integration {
    use super::*;

    #[test]
    fn wait_until_waits_for_an_item_and_returns_when_it_is_already_present() {
        let recorder = Recorder::new();
        let (checking, checked) = mpsc::channel();
        let writer = {
            let recorder = recorder.clone();
            thread::spawn(move || {
                checked.recv().unwrap();
                recorder.push(42);
            })
        };

        recorder.wait_until(|items| {
            if items.is_empty() {
                checking.send(()).unwrap();
            }
            items.contains(&42)
        });
        assert_eq!(recorder.all(), vec![42]);
        writer.join().unwrap();

        recorder.wait_until(|items| items.contains(&42));
        assert_eq!(recorder.all(), vec![42]);
    }

    #[test]
    #[should_panic(expected = "hang guard")]
    fn wait_until_panics_with_the_hang_guard_when_the_item_never_comes() {
        Recorder::<i32>::new().wait_until_within(Duration::from_millis(50), |items| items.contains(&1));
    }

    #[test]
    #[should_panic(expected = "hang guard")]
    fn finish_or_hang_panics_with_the_hang_guard_when_the_work_is_stuck() {
        let (_keep, stuck) = mpsc::channel::<()>();
        // The timed-out worker is left detached; unwinding drops the sender and releases it.
        finish_or_hang(Duration::from_millis(50), "stuck work", move || {
            let _ = stuck.recv();
        });
    }

    #[test]
    #[should_panic(expected = "distinct worker panic")]
    fn finish_or_hang_re_raises_a_panic_from_the_work() {
        finish_or_hang(HANG, "panicking work", || panic!("distinct worker panic"));
    }

    #[test]
    fn finish_or_hang_returns_when_the_work_finishes() {
        let (sent, received) = mpsc::channel();
        finish_or_hang(HANG, "sending work", move || sent.send(42).unwrap());
        assert_eq!(received.recv().unwrap(), 42);
    }

    #[test]
    fn rit_caught_up_or_hang_returns_once_the_held_root_caught_up() {
        let root = indexed_repo("caught-up-or-hang-repo");
        let (service, _recorded) = service_with("caught-up-or-hang", |o| o.timing.open_wait = Duration::ZERO);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Opening);
        caught_up_or_hang(&service.shared, &root.to_string_lossy());
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        let key = root.to_string_lossy().into_owned();
        assert!(service.shared.lock().holds[&default_key(&key)].caught_up);
    }
}
