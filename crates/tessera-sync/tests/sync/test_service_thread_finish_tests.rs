use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use crate::test_service_thread::TestServiceThread;

type Requests = Arc<Mutex<Option<mpsc::Sender<String>>>>;

fn waiting_thread() -> (TestServiceThread, Requests, Arc<AtomicBool>) {
    let (sender, inbox) = mpsc::channel();
    let requests = Arc::new(Mutex::new(Some(sender)));
    let completed = Arc::new(AtomicBool::new(false));
    let in_thread = completed.clone();
    let (ended, finished) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        for _ in inbox {}
        in_thread.store(true, Ordering::Release);
        let _ = ended.send(());
    });
    (TestServiceThread { requests: requests.clone(), thread: Some(thread), finished }, requests, completed)
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("finish_closes_the_pipe_observes_end_and_is_idempotent", move || {
        let (mut guard, requests, completed) = waiting_thread();
        assert!(guard.finish().is_ok());
        assert!(requests.lock().unwrap().is_none());
        assert!(completed.load(Ordering::Acquire));
        assert!(guard.thread.is_none());
        assert!(guard.finish().is_ok());
    });

    cases.check("finish_recovers_a_poisoned_request_mutex_to_close_and_join", move || {
        let (mut guard, requests, completed) = waiting_thread();
        let for_panic = requests.clone();
        let outcome = std::panic::catch_unwind(move || {
            let _locked = for_panic.lock().unwrap();
            panic!("exercise poisoned teardown mutex");
        });
        assert!(outcome.is_err());
        assert!(guard.finish().is_ok());
        assert!(requests.lock().unwrap_err().into_inner().is_none());
        assert!(completed.load(Ordering::Acquire));
    });
}
