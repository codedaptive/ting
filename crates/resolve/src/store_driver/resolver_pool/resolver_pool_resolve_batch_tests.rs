// codechi:test rit
use super::failing_pool_test_support::{hold_until_done, start_hooked, Hooks};
use super::pool_test_support::{db, non_prerequisites, reader, reference, sequential, write_file};
use super::ChunkOut;
use ::resolve_base::test_support::TempStore;
use ::shared::Language;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

mod integration {
    use super::super::ResolverPool;
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_out_of_order_chunks_merge_in_index_order_and_ticks_are_cumulative() {
        let t = TempStore::new("pool-out-of-order-chunks");
        std::thread::scope(|scope| {
            let hooks = hold_until_done("first", "second");
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            let refs = vec![reference("first"), reference("second"), reference("third")];
            let mut ticks = Vec::new();
            let result = pool
                .resolve_batch(vec![vec![refs[0].clone()], refs[1..].to_vec()], &mut |n| {
                    ticks.push(n);
                    ControlFlow::Continue(())
                })
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(
                result
                    .unresolved
                    .iter()
                    .map(|r| r.reference_name.as_str())
                    .collect::<Vec<_>>(),
                ["first", "second", "third"]
            );
            assert_eq!(result.stats.total, 3);
            assert_eq!(result.stats.unresolved, 3);
            assert_eq!(result, sequential(&t, &refs));
            assert_eq!(ticks, [2, 3]);
            let mut empty_ticks = Vec::new();
            assert_eq!(
                pool.resolve_batch(vec![], &mut |n| {
                    empty_ticks.push(n);
                    ControlFlow::Continue(())
                })
                    .unwrap()
                    .continue_value()
                    .unwrap(),
                ChunkOut::default()
            );
            assert!(empty_ticks.is_empty());
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_failed_chunk_poisoning_is_permanent() {
        let t = TempStore::new("pool-failed-chunk-poisoning");
        std::thread::scope(|scope| {
            let forgets = Arc::new(AtomicUsize::new(0));
            let hooks = Hooks {
                before_run: Some(Arc::new(|_, refs| {
                    if refs[0].reference_name == "x" {
                        return Err("broken".into());
                    }
                    Ok(())
                })),
                before_forget: Some(Arc::new({
                    let forgets = forgets.clone();
                    move |_, _| {
                        forgets.fetch_add(1, Ordering::SeqCst);
                    }
                })),
                ..Hooks::default()
            };
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            assert!(pool
                .resolve_batch(vec![vec![reference("x")]], &mut |_| ControlFlow::Continue(()))
                .is_err());
            assert!(pool.resolve_batch(vec![], &mut |_| ControlFlow::Continue(())).is_err());
            pool.forget_supertypes(&["type".into()]);
            assert!(
                pool.queue.state.lock().unwrap().forgets.iter().all(|pending| pending.is_empty()),
                "a failed pool queues no forget"
            );
            drop(pool);
            assert_eq!(
                forgets.load(Ordering::SeqCst),
                0,
                "a failed pool forwards no forget"
            );
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_panicked_worker_is_reported_as_failure() {
        let t = TempStore::new("pool-panicked-worker");
        std::thread::scope(|scope| {
            let hooks = Hooks {
                before_run: Some(Arc::new(|_, refs| {
                    if refs[0].reference_name == "x" {
                        panic!("worker panic");
                    }
                    Ok(())
                })),
                ..Hooks::default()
            };
            let pool = start_hooked(scope, &db(&t), &t.root(), 2, hooks).unwrap();
            assert!(pool
                .resolve_batch(vec![vec![reference("x")]], &mut |_| ControlFlow::Continue(()))
                .is_err());
            drop(pool);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_chunk_deduplicates_type_member_edges_across_tick_slices() {
        let t = TempStore::new("pool-type-member-slices");
        write_file(
            &t,
            "A.swift",
            "struct Tool {}\nfunc caller() { Tool.missing() }\n",
            Language::Swift,
        );
        let call = non_prerequisites(&t)
            .into_iter()
            .find(|r| r.reference_name == "Tool.missing")
            .unwrap();
        let refs = vec![call; 130];
        let expected = sequential(&t, &refs);
        assert_eq!(expected.type_member_edges.len(), 1);
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, reader(db(&t)), &t.root(), 2, Default::default()).unwrap();
            let mut ticks = Vec::new();
            let actual = pool
                .resolve_batch(vec![refs], &mut |n| {
                    ticks.push(n);
                    ControlFlow::Continue(())
                })
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(ticks, [64, 128, 130]);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_parallel_matches_sequential_for_split_swift_file() {
        let t = TempStore::new("pool-split-swift");
        write_file(
            &t,
            "A.swift",
            "struct MyTool: ParsableCommand {}\nfunc caller() {\n MyTool.main()\n MyTool.main()\n MyTool.main()\n MyTool.main()\n MyTool.main()\n}\n",
            Language::Swift,
        );
        let mut refs: Vec<_> = non_prerequisites(&t)
            .into_iter()
            .filter(|r| r.reference_name == "MyTool.main")
            .collect();
        assert_eq!(refs.len(), 5);
        refs.insert(1, refs[0].clone());
        let expected = sequential(&t, &refs);
        assert_eq!(expected.type_member_edges.len(), 5);
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, reader(db(&t)), &t.root(), 2, Default::default()).unwrap();
            let chunks = refs.chunks(2).map(|chunk| chunk.to_vec()).collect();
            let actual = pool
                .resolve_batch(chunks, &mut |_| ControlFlow::Continue(()))
                .unwrap()
                .continue_value()
                .unwrap();
            assert_eq!(actual, expected);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_parallel_matches_sequential_for_file_aligned_splits() {
        let t = TempStore::new("pool-aligned-splits");
        write_file(
            &t,
            "A.swift",
            "struct Tool {}\nfunc swiftCaller() { Tool.missing() }\n",
            Language::Swift,
        );
        write_file(
            &t,
            "B.rs",
            "fn alpha() {}\nfn beta() {}\nfn caller() { alpha(); beta(); }\n",
            Language::Rust,
        );
        let refs = non_prerequisites(&t);
        let swift: Vec<_> = refs
            .iter()
            .filter(|r| r.file_path.as_deref() == Some("A.swift"))
            .cloned()
            .collect();
        let rust: Vec<_> = refs
            .iter()
            .filter(|r| r.file_path.as_deref() == Some("B.rs"))
            .cloned()
            .collect();
        assert!(!swift.is_empty());
        assert!(rust.len() >= 2);
        let ordered: Vec<_> = swift.iter().chain(&rust).cloned().collect();
        let expected = sequential(&t, &ordered);
        for workers in [2, 4] {
            for split in [true, false] {
                std::thread::scope(|scope| {
                    let pool = ResolverPool::start(scope, reader(db(&t)), &t.root(), workers, Default::default()).unwrap();
                    let chunks = if split {
                        vec![swift.clone(), rust.clone()]
                    } else {
                        vec![ordered.clone()]
                    };
                    let mut ticks = Vec::new();
                    let actual = pool
                        .resolve_batch(chunks, &mut |n| {
                            ticks.push(n);
                            ControlFlow::Continue(())
                        })
                        .unwrap()
                        .continue_value()
                        .unwrap();
                    assert_eq!(actual, expected);
                    assert_eq!(ticks.last(), Some(&ordered.len()));
                    assert!(ticks.windows(2).all(|pair| pair[0] < pair[1]));
                });
            }
        }
    }
}
