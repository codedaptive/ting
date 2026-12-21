// codechi:test rit
use super::failing_pool_test_support::{hold_until_done, start_failing, start_hooked};
use super::pool_message::FromWorker;
use super::pool_test_support::{db, reference, sequential};
use super::ResolverPool;
use ::resolve_base::test_support::TempStore;
use std::ops::ControlFlow;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_begun_batch_completes_without_finish() {
        let t = TempStore::new("pool-begin-without-finish");
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, &db(&t), &t.root(), 2).unwrap();
            pool.begin_batch(
                (0..9)
                    .map(|i| vec![reference(&format!("ref{i}"))])
                    .collect(),
            )
            .unwrap();
            let mut indexes = Vec::new();
            // This bound only stops a hang; it measures nothing.
            while let Ok(message) = pool.outbox.recv_timeout(std::time::Duration::from_secs(30)) {
                if let FromWorker::Done { index, .. } = message {
                    indexes.push(index);
                    if indexes.len() == 9 {
                        break;
                    }
                }
            }
            indexes.sort_unstable();
            assert_eq!(indexes, (0..9).collect::<Vec<_>>());
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_begin_finish_merges_seven_chunks_in_index_order_like_resolve_batch() {
        let t = TempStore::new("pool-begin-finish-seven");
        std::thread::scope(|scope| {
            let hooks = hold_until_done("one", "two");
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            let refs: Vec<_> = ["one", "two", "three", "four", "five", "six", "seven"]
                .iter()
                .map(|name| reference(name))
                .collect();
            let chunks: Vec<_> = refs.iter().cloned().map(|r| vec![r]).collect();
            let batch = pool.begin_batch(chunks.clone()).unwrap();
            let result = pool
                .finish_batch(batch, &mut |_| ControlFlow::Continue(()))
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(result, sequential(&t, &refs));
            let baseline = pool
                .resolve_batch(chunks, &mut |_| ControlFlow::Continue(()))
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(baseline, sequential(&t, &refs));
            assert_eq!(result, baseline);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_two_begun_batches_keep_outputs_and_ticks_separate() {
        let t = TempStore::new("pool-two-begun-batches");
        std::thread::scope(|scope| {
            let hooks = hold_until_done("a0", "b0");
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            let a = vec![reference("a0"), reference("a1")];
            let b = vec![reference("b0"), reference("b1")];
            let first = pool.begin_batch(vec![a.clone()]).unwrap();
            let second = pool
                .begin_batch(b.iter().cloned().map(|r| vec![r]).collect())
                .unwrap();
            let mut first_ticks = Vec::new();
            let first_result = pool
                .finish_batch(first, &mut |n| {
                    first_ticks.push(n);
                    ControlFlow::Continue(())
                })
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(first_result, sequential(&t, &a));
            assert_eq!(first_ticks, [2]);
            let mut second_ticks = Vec::new();
            let second_result = pool
                .finish_batch(second, &mut |n| {
                    second_ticks.push(n);
                    ControlFlow::Continue(())
                })
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(second_result, sequential(&t, &b));
            assert_eq!(second_ticks, [1, 2]);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_begin_batch_rejects_a_previously_failed_pool() {
        let t = TempStore::new("pool-begin-after-failure");
        std::thread::scope(|scope| {
            let seen = Arc::new(AtomicUsize::new(0));
            let pool = start_failing(scope, &db(&t), &t.root(), 2, 1, seen).unwrap();
            assert!(pool
                .resolve_batch(vec![vec![reference("failure")]], &mut |_| ControlFlow::Continue(()))
                .is_err());
            assert!(pool.begin_batch(vec![vec![reference("later")]]).is_err());
        });
    }
}
