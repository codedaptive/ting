// codechi:test rit
use super::failing_pool_test_support::{start_hooked, Hooks};
use super::pool_message::FromWorker;
use super::pool_test_support::{db, reader, reference};
use super::store_worker::store_worker;
use super::ResolverPool;
use ::resolve_base::test_support::TempStore;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_dropping_a_pool_after_a_batch_ends_and_joins_every_worker_inside_the_scope() {
        let t = TempStore::new("drop-after-batch");
        let (db, root) = (db(&t), t.root());
        std::thread::scope(|scope| {
            let exits = Arc::new(AtomicUsize::new(0));
            let body = {
                let exits = exits.clone();
                move |worker, inbox, out| {
                    store_worker(worker, &reader(db.clone()), &root, inbox, out, &Default::default());
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            };
            let pool = ResolverPool::start_with(scope, 3, body).unwrap();
            let chunks = (0..5).map(|n| vec![reference(&format!("r{n}"))]).collect();
            assert!(matches!(
                pool.resolve_batch(chunks, &mut |_| ControlFlow::Continue(())),
                Ok(ControlFlow::Continue(_))
            ));
            assert_eq!(
                exits.load(Ordering::SeqCst),
                0,
                "workers wait while the pool lives"
            );
            drop(pool);
            assert_eq!(exits.load(Ordering::SeqCst), 3);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_dropping_a_pool_whose_worker_panicked_does_not_panic_the_scope() {
        let t = TempStore::new("drop-after-panic");
        let exits = Arc::new(AtomicUsize::new(0));
        let hooks = Hooks {
            before_forget: Some(Arc::new(|worker: usize, _: &[String]| {
                if worker == 0 {
                    panic!("worker panic");
                }
            })),
            after_serve: Some(Arc::new({
                let exits = exits.clone();
                move |_| {
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            })),
            ..Hooks::default()
        };
        std::thread::scope(|scope| {
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            pool.forget_supertypes(&["type".into()]);
            // Worker 0 panics on its forget. Closing drops forgets not yet taken, so wait for that panic before the
            // drop closes the queue.
            assert!(matches!(
                pool.outbox.recv(),
                Ok(FromWorker::Exited { worker: 0 })
            ));
            drop(pool);
        });
        assert_eq!(exits.load(Ordering::SeqCst), 1);
    }
}
