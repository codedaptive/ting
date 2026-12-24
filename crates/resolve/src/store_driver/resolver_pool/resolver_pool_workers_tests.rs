// codechi:test rit
use super::pool_test_support::{db, reader};
use super::ResolverPool;
use ::resolve_base::test_support::TempStore;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_workers_is_the_number_asked_for_up_to_sixteen() {
        let t = TempStore::new("pool-workers");
        let (db, root) = (db(&t), t.root());
        std::thread::scope(|scope| {
            for (asked, runs) in [(2, 2), (4, 4), (5, 5), (16, 16), (17, 16)] {
                assert_eq!(
                    ResolverPool::start(scope, reader(db.clone()), &root, asked, Default::default())
                        .unwrap()
                        .workers(),
                    runs
                );
            }
        });
    }
}
