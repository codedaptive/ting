// codechi:test rit
mod integration {
    use super::super::drive_parallel::drive_parallel;
    use super::super::parallel_resolve::ParallelResolve;
    use super::super::parallel_test_support::{pending, sequential, snapshot};
    use super::super::resolver_pool::failing_pool_test_support::start_failing;
    use ::extract::extract_file;
    use ::resolve_base::test_support::TempStore;
    use ::shared::{FileRecord, Language};
    use ::store::location::DATABASE_FILENAME;
    use ::store::StoreBatch;
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
    use std::ops::ControlFlow;

    fn calls_project(name: &str) -> TempStore {
        let t = TempStore::new(name);
        let path = "calls.rs";
        let content = "fn alpha() {}\nfn beta() {}\nfn caller() { alpha(); beta(); missing(); absent(); }\n";
        t.write(path, content);
        let mut found = extract_file(path, content, Language::Rust).unwrap();
        for r in &mut found.unresolved_references {
            r.file_path = Some(path.into());
            r.language = Some(Language::Rust);
        }
        let file = FileRecord { path: path.into(), content_hash: "h".into(), language: Language::Rust, size: content.len() as u64, modified_at: 0, indexed_at: 0, node_count: found.nodes.len() as u32, errors: None, test_level: None, generated: None, reads_env: None };
        t.store.write_batch(&StoreBatch { nodes: &found.nodes, edges: &found.edges, references: &found.unresolved_references, files: &[file] }).unwrap();
        assert!(t.store.pending_references_after(0, 100, Some(true)).unwrap().is_empty());
        assert!(t.store.pending_references_after(0, 100, Some(false)).unwrap().len() >= 4);
        t
    }

    fn check_chunk_failure(fail_at: usize) {
        let expected_store = calls_project("failure-sequential");
        let original = pending(&expected_store);
        let expected = sequential(&expected_store, 1);
        let t = calls_project("failure-parallel");
        let root = t.root();
        let db = root.parent().unwrap().join("index").join(DATABASE_FILENAME);
        let seen = Arc::new(AtomicUsize::new(0));
        let mut progress = Vec::new();
        let actual = drive_parallel(
            super::super::drive_parallel_job::DriveParallelJob {
                store: &t.store,
                root: &root,
                files: None,
                options: ParallelResolve {
                    workers: 2,
                    chunk: 10_000,
                    min_refs: 0,
                },
                batch_size: 1,
                fan_out_from: 1,
            },
            |scope, workers| start_failing(scope, &db, &root, workers, fail_at, Arc::clone(&seen)),
            &mut |n| {
                progress.push(n);
                ControlFlow::Continue(())
            },
        )
        .unwrap()
        .run;
        assert!(seen.load(Ordering::SeqCst) >= fail_at, "the injected failure must be reached");
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
        assert_eq!(progress.last(), Some(&actual.stats.total));
        let mut previous = 0;
        for n in progress { assert!(n > previous, "{previous} -> {n}"); previous = n; }
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_first_pooled_chunk_failure_falls_back_without_losing_results() {
        check_chunk_failure(1);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_later_pooled_chunk_failure_falls_back_without_losing_results() {
        check_chunk_failure(3);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_second_dependents_chunk_failure_falls_back_after_pipeline_candidate() {
        check_chunk_failure(2);
    }
}
