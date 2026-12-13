use std::sync::{mpsc, Arc, Mutex};

use crate::test_service_thread::TestServiceThread;

fn serving_thread(fails: bool) -> TestServiceThread {
    let (sender, inbox) = mpsc::channel::<String>();
    let requests = Arc::new(Mutex::new(Some(sender)));
    let (ended, finished) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        for _ in inbox {}
        if fails {
            std::panic::panic_any("expected serving-thread failure");
        }
        let _ = ended.send(());
    });
    TestServiceThread { requests, thread: Some(thread), finished }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("join_closes_the_request_pipe_and_returns_success", move || {
        assert!(serving_thread(false).join().is_ok());
    });

    cases.check("join_returns_the_serving_threads_panic_without_panicking_in_drop", move || {
        let error = serving_thread(true).join().unwrap_err();
        assert_eq!(error.downcast_ref::<&str>(), Some(&"expected serving-thread failure"));
    });
}
