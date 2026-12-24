// codechi:test rit
use super::pool_message::FromWorker;
use super::pool_test_support::{db, reader};
use super::ResolverPool;
use ::resolve_base::test_support::TempStore;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_the_pool_holds_no_outbox_sender_so_its_outbox_disconnects_once_every_worker_ends() {
        let t = TempStore::new("pool-outbox");
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, reader(db(&t)), &t.root(), 2, Default::default()).unwrap();
            assert!(!pool.failed.get());
            pool.queue.close();
            let mut exited: Vec<usize> = (0..2)
                .map(|_| match pool.outbox.recv() {
                    Ok(FromWorker::Exited { worker }) => worker,
                    other => panic!("expected an exit, got {other:?}"),
                })
                .collect();
            exited.sort();
            assert_eq!(exited, [0, 1]);
            assert!(pool.outbox.recv().is_err());
        });
    }
}
