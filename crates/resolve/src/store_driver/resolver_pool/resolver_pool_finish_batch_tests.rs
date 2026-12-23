// codechi:test rit
use super::failing_pool_test_support::{start_failing, start_hooked, Hooks};
use super::pool_test_support::{db, reference, sequential};
use ::resolve_base::test_support::TempStore;
use std::ops::ControlFlow;
use std::sync::atomic::AtomicUsize;
use std::sync::{mpsc, Arc, Mutex};

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_finish_delivers_ticks_already_sent_before_it_starts() {
        let t = TempStore::new("pool-finish-ticks-already-sent");
        std::thread::scope(|scope| {
            let (sent, received) = mpsc::channel();
            let sent = Mutex::new(sent);
            let hooks = Hooks {
                after_run: Some(Arc::new(move |_, _| sent.lock().unwrap().send(()).unwrap())),
                ..Hooks::default()
            };
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            let refs = vec![reference("one"), reference("two"), reference("three")];
            let batch = pool.begin_batch(vec![refs.clone()]).unwrap();
            received.recv().unwrap();
            let mut ticks = Vec::new();
            let result = pool
                .finish_batch(batch, &mut |n| {
                    ticks.push(n);
                    ControlFlow::Continue(())
                })
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(result, sequential(&t, &refs));
            assert_eq!(ticks, [3]);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_finish_reports_worker_failure_and_poisons_later_begin() {
        let t = TempStore::new("pool-finish-failure");
        std::thread::scope(|scope| {
            let seen = Arc::new(AtomicUsize::new(0));
            let pool = start_failing(scope, &db(&t), &t.root(), 2, 1, seen).unwrap();
            let batch = pool.begin_batch(vec![vec![reference("failure")]]).unwrap();
            assert!(pool.finish_batch(batch, &mut |_| ControlFlow::Continue(())).is_err());
            assert!(pool.begin_batch(vec![vec![reference("later")]]).is_err());
        });
    }
}
