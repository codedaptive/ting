// codechi:test zit
use super::exit_guard::ExitGuard;
use super::pool_message::FromWorker;
use std::sync::mpsc;

#[test]
fn zut_dropping_the_guard_reports_the_exit_once() {
    let (outbox, receive) = mpsc::channel();
    drop(ExitGuard { worker: 5, outbox });
    assert!(matches!(receive.recv(), Ok(FromWorker::Exited { worker: 5 })));
    assert!(receive.recv().is_err());
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_panicking_thread_still_reports_its_exit() {
        let (outbox, receive) = mpsc::channel();
        std::thread::scope(|scope| {
            let joined = scope
                .spawn(move || {
                    let _exit = ExitGuard { worker: 2, outbox };
                    panic!("worker panic");
                })
                .join();
            assert!(joined.is_err());
        });
        assert!(matches!(receive.recv(), Ok(FromWorker::Exited { worker: 2 })));
    }
}
