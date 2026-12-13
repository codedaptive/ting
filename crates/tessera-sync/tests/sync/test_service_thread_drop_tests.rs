use std::sync::{mpsc, Arc, Mutex};

use crate::support::temp_tree;
use crate::test_service_thread::TestServiceThread;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("a_service_is_closed_and_joined_before_its_tree_on_success_and_unwind", move || {
        // Residual limit: a handler or writer stuck beyond the 60 s end-event ceiling fails teardown and may outlive
        // its tree. This thread ends as soon as its request pipe closes, without sleeps or a real timeout wait.
        for panics in [false, true] {
            let (send, take) = mpsc::channel();
            let outcome = std::panic::catch_unwind(move || {
                let tree = temp_tree("cleanup-service");
                let (requests, inbox) = mpsc::channel::<String>();
                let requests = Arc::new(Mutex::new(Some(requests)));
                let (done, finished) = mpsc::channel();
                let (ended, end) = mpsc::channel();
                let root = tree.root.clone();
                let serving = TestServiceThread {
                    requests: requests.clone(),
                    thread: Some(std::thread::spawn(move || {
                        for _ in inbox {}
                        // Teardown must wait for the service's final filesystem write while its root still exists.
                        std::fs::write(root.join("last-write"), "joined").unwrap();
                        done.send(()).unwrap();
                        let _ = ended.send(());
                    })),
                    finished: end,
                };
                // Keep a sender holder outside the unwinding stack: only the serving guard can close this pipe.
                send.send((tree.root.clone(), finished, requests.clone())).unwrap();
                if panics {
                    panic!("exercise service cleanup");
                }
                drop(serving);
                assert!(requests.lock().unwrap().is_none());
            });
            assert_eq!(outcome.is_err(), panics);
            let (path, finished, requests) = take.recv().unwrap();
            assert!(requests.lock().unwrap().is_none(), "the guard must close even a retained request sender");
            finished.try_recv().expect("the service finished before unwinding reached the tree");
            assert!(!path.exists());
        }
    });

    cases.check("drop_reports_a_thread_failure_but_preserves_an_existing_test_panic", move || {
        for main_panics in [false, true] {
            let outcome = std::panic::catch_unwind(move || {
                let (sender, inbox) = mpsc::channel::<String>();
                let (ended, finished) = mpsc::channel::<()>();
                let guard = TestServiceThread {
                    requests: Arc::new(Mutex::new(Some(sender))),
                    thread: Some(std::thread::spawn(move || {
                        let _end_sender = ended;
                        for _ in inbox {}
                        std::panic::panic_any("expected worker failure");
                    })),
                    finished,
                };
                if main_panics {
                    std::panic::panic_any("expected main test failure");
                }
                drop(guard);
            });
            let error = outcome.unwrap_err();
            let expected = if main_panics { "expected main test failure" } else { "expected worker failure" };
            assert_eq!(error.downcast_ref::<&str>(), Some(&expected));
        }
    });
}
