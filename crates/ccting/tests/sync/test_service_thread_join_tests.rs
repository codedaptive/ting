// codechi:test zit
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

#[test]
fn join_closes_the_request_pipe_and_returns_success() {
    assert!(serving_thread(false).join().is_ok());
}

#[test]
fn join_returns_the_serving_threads_panic_without_panicking_in_drop() {
    let error = serving_thread(true).join().unwrap_err();
    assert_eq!(error.downcast_ref::<&str>(), Some(&"expected serving-thread failure"));
}
