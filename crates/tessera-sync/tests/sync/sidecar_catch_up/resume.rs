use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_a_resumed_folds_search_stamp_is_taken_before_its_finish", move || {
        let tree = temp_tree("sidecar-fold-resumed");
        let root = tree.root.join("repo");
        indexed_repo(&root);
        write(&root, "edit.rs", "pub fn edited() {}\n");
        git(&root, &["commit", "-q", "-am", "edit"]);
        let db = database_path(&root);
        let store = Store::open_writer(&db).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, files_per_batch: 1, ..IndexOptions::default() };
        // A cancelled sync still sends its written rows; unwind at the first write to model a stopped process before that batch.
        let mut progress = interrupt_after_first_write;
        let mut search = Some(SearchWriter::open(&db).unwrap());
        let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fold_in(&root, &store, &vcs, &options, &mut search, &mut progress, None)
        }));
        assert!(interrupted.is_err(), "the first row was not written");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        drop(search);
        let mut search = Some(SearchWriter::open(&db).unwrap());
        assert_ne!(search.as_mut().unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()), "interrupted sidecar must lag");
        let observer = FinishObserver { db: db.clone(), last: Mutex::new(None) };
        let resumed = fold_in(&root, &store, &observer, &options, &mut search, &mut |_| {}, None).unwrap().unwrap();
        assert!(resumed.success && !resumed.cancelled, "{resumed:?}");
        let content = store.content_revision().unwrap();
        let (stamp, completion) = observer.last.lock().unwrap().take().unwrap();
        assert_eq!(completion, IndexCompletion::Incomplete, "finish has not written yet");
        assert_eq!(stamp, Some(content), "the sidecar must be stamped before the finish; resumed={resumed:?}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(content));
        drop(search);
        assert!(!checked_search_ids(&store, &db, "edited").is_empty());
    });

    cases.check("zit_a_resumed_whole_tree_syncs_rows_are_searchable_after_it_finishes", move || {
        let tree = temp_tree("sidecar-sync-resumed");
        let root = tree.root.join("repo");
        indexed_repo(&root);
        write(&root, "edit.rs", "pub fn edited() {}\n");
        let db = database_path(&root);
        let store = Store::open_writer(&db).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, files_per_batch: 1, ..IndexOptions::default() };
        let mut search = SearchWriter::open(&db).unwrap();
        let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sync_repo(&root, &store, &options, &mut search, &mut interrupt_after_first_write, None)
        }));
        assert!(interrupted.is_err());
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        drop(search);
        let mut search = SearchWriter::open(&db).unwrap();
        let resumed = sync_repo(&root, &store, &options, &mut search, &mut |_| {}, None).unwrap();
        assert!(resumed.success && !resumed.cancelled, "{resumed:?}");
        drop(search);
        assert!(!checked_search_ids(&store, &db, "edited").is_empty());
    });

    cases.check("zit_a_resumed_cold_builds_rows_are_searchable_after_its_resume", move || {
        let tree = temp_tree("sidecar-build-resumed");
        let root = tree.root.join("repo");
        committed_repo(&root);
        let db = database_path(&root);
        let store = Store::open_writer(&db).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, files_per_batch: 1, ..IndexOptions::default() };
        let mut search = SearchWriter::open(&db).unwrap();
        let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            store.with_cold_build(|store| {
                index_repo(&root, store, &options, &mut search, &mut interrupt_after_first_write, None)
            })
        }));
        assert!(interrupted.is_err());
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        assert!(!store.nodes_by_name("edit").unwrap().is_empty());
        drop(search);
        let mut search = SearchWriter::open(&db).unwrap();
        let resumed = sync_repo(&root, &store, &options, &mut search, &mut |_| {}, None).unwrap();
        assert!(resumed.success && !resumed.cancelled, "{resumed:?}");
        drop(search);
        assert!(!checked_search_ids(&store, &db, "edit").is_empty());
    });
}
