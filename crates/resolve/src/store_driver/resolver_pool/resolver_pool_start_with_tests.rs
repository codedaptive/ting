// codechi:test rit
use super::pool_test_support::{db, reader};
use super::store_worker::store_worker;
use super::ResolverPool;
use ::resolve_base::test_support::TempStore;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn zut_start_returns_the_open_failure_reason() {
    std::thread::scope(|scope| {
        let result = ResolverPool::start_with(scope, 2, |worker, _, out| {
            out.send(super::pool_message::FromWorker::OpenFailed {
                worker,
                reason: "reader unavailable".into(),
            })
            .unwrap();
        });
        assert_eq!(result.err().as_deref(), Some("reader unavailable"));
    });
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_start_rejects_small_pools_and_drop_joins_every_worker() {
        let t = TempStore::new("start-with-caps");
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
            assert!(ResolverPool::start_with(scope, 0, body.clone()).is_err());
            assert!(ResolverPool::start_with(scope, 1, body.clone()).is_err());
            let pool = ResolverPool::start_with(scope, 9, body).unwrap();
            assert_eq!(pool.workers(), 9);
            drop(pool);
            assert_eq!(exits.load(Ordering::SeqCst), 9);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_failed_open_joins_every_spawned_worker_before_returning_an_error() {
        let t = TempStore::new("start-with-failed-open");
        let (db, missing, root) = (db(&t), t.root().join("missing.db"), t.root());
        std::thread::scope(|scope| {
            let exits = Arc::new(AtomicUsize::new(0));
            let body = {
                let exits = exits.clone();
                move |worker, inbox, out| {
                    let path = if worker == 0 { &missing } else { &db };
                    store_worker(worker, &reader(path.clone()), &root, inbox, out, &Default::default());
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            };
            assert!(ResolverPool::start_with(scope, 4, body).is_err());
            assert_eq!(exits.load(Ordering::SeqCst), 4);
        });
    }
}
