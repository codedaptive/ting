// codechi:test rit
//! `resolve_scoped_step` on a real store: `Some(files)` tries only those files' pending references, `Some(&[])` tries
//! nothing and still `Ran`, `None` tries every one. Joins the step, the store's pending reads and writes, and the
//! store driver (the sync's first pass over its changed files).

mod integration {
    use ::repo_state::git::temp_dir;
    use ::repo_state::git::test_dir::TestDir;
    use ::store::Store;

    use super::super::index_test_support::write;
    use super::super::resolve_scoped_step::resolve_scoped_step;
    use super::super::{index_repo, IndexOptions, IndexResult, ResolutionOutcome};
    use crate::NoSearchSink;

    /// a.ts and b.ts each import `helper` from u.ts and call it, built with resolution off: three pending references
    /// in each (the module, the imported name, the call), none in u.ts.
    fn pending(name: &str) -> (TestDir, Store, IndexResult) {
        let dir = temp_dir(name);
        let root = dir.join("project");
        let caller = |f: &str| format!("import {{ helper }} from './u';\nexport function {f}() {{\n  helper();\n}}\n");
        write(&root, "a.ts", &caller("runA"));
        write(&root, "b.ts", &caller("runB"));
        write(&root, "u.ts", "export function helper() {}\n");
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        let options = IndexOptions { resolve: false, ..IndexOptions::default() };
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert_eq!((left(&store, "a.ts"), left(&store, "b.ts"), left(&store, "u.ts")), (3, 3, 0));
        (dir.subdir("project"), store, result)
    }

    /// How many references of `file` are still pending.
    fn left(store: &Store, file: &str) -> usize {
        store.pending_references_in_files_after(&[file.to_string()], 0, 100, None).unwrap().len()
    }

    fn tried(store: &Store, root: &TestDir, result: &mut IndexResult, files: Option<&[String]>) -> usize {
        let outcome = resolve_scoped_step(store, root, &IndexOptions::default(), result, &mut |_| {}, files, &|| false);
        let ResolutionOutcome::Ran(run) = outcome else { panic!("did not run: {outcome:?}") };
        run.stats.total
    }

    #[test]
    fn rit_stop_before_or_during_resolution_leaves_pending_references() {
        for (cancelled, stop) in [(false, true), (true, false)] {
            let (root, store, mut result) = pending("scoped-step-stop");
            result.cancelled = cancelled;
            let outcome = resolve_scoped_step(
                &store, &root, &IndexOptions::default(), &mut result, &mut |_| {}, None, &|| stop,
            );
            assert!(matches!(outcome, ResolutionOutcome::NotRun { .. }), "stop={stop}");
            assert_eq!((left(&store, "a.ts"), left(&store, "b.ts")), (3, 3), "stop={stop}");
        }
        let (root, store, mut result) = pending("scoped-step-stop-running");
        let tried = std::cell::Cell::new(0);
        let outcome = resolve_scoped_step(
            &store,
            &root,
            &IndexOptions { resolve_batch: 1, ..IndexOptions::default() },
            &mut result,
            &mut |report| tried.set(report.current),
            None,
            &|| tried.get() > 0,
        );
        let ResolutionOutcome::Ran(run) = outcome else { panic!("did not run: {outcome:?}") };
        assert!(run.stopped && result.cancelled);
        assert_eq!(run.stats.total, 1);
        assert!(store.pending_references_count().unwrap() > 0);
    }

    #[test]
    fn rit_some_files_resolves_only_those_files_pending_references() {
        let (root, store, mut result) = pending("scoped-step-some");
        let edges_before = result.edges_created;
        assert_eq!(tried(&store, &root, &mut result, Some(&["a.ts".to_string()])), 3);
        assert_eq!((left(&store, "a.ts"), left(&store, "b.ts")), (0, 3), "b.ts is not tried");
        assert_eq!(result.edges_created - edges_before, 3, "a.ts's module import, name import and call");
    }

    #[test]
    fn rit_no_files_tries_nothing_and_still_runs() {
        let (root, store, mut result) = pending("scoped-step-empty");
        let edges_before = result.edges_created;
        assert_eq!(tried(&store, &root, &mut result, Some(&[])), 0);
        assert_eq!((left(&store, "a.ts"), left(&store, "b.ts")), (3, 3));
        assert_eq!(result.edges_created, edges_before);
    }

    #[test]
    fn rit_none_resolves_every_pending_reference() {
        let (root, store, mut result) = pending("scoped-step-none");
        let edges_before = result.edges_created;
        assert_eq!(tried(&store, &root, &mut result, None), 6);
        assert_eq!((left(&store, "a.ts"), left(&store, "b.ts")), (0, 0));
        assert_eq!(result.edges_created - edges_before, 6);
    }
}
