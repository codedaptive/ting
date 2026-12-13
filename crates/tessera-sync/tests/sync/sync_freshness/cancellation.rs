use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_freshness_u1b_a_no_row_whole_tree_sync_stays_complete", move || {
        let tree = temp_tree("freshness-empty-whole-tree");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        let head = git(&root, &["rev-parse", "HEAD"]);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        let before = store.write_count().unwrap();
        let mut first_completion = None;
        let mut progress = |_: &IndexProgress| {
            if first_completion.is_none() {
                first_completion = Some(store.completion().unwrap());
            }
        };
        let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
        let result = sync_project_with_store(&root, &store, &mut None, &full, &options(&vcs), &mut progress, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(first_completion, Some(IndexCompletion::Complete));
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), before);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    });

    cases.check("zit_freshness_u1b_a_whole_tree_sync_cut_before_its_first_row_leaves_the_last_finished_state", move || {
        let tree = temp_tree("freshness-cancel-before-row");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let head = git(&root, &["rev-parse", "HEAD"]);
        edit_and_commit(&root);
        let store = Store::open_writer(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
        let before = store.write_count().unwrap();
        let cancel = AtomicBool::new(false);
        let mut progress = |p: &IndexProgress| {
            if !cancel.load(Ordering::SeqCst) {
                assert_eq!(p.phase, IndexPhase::Scanning);
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
        let result = sync_project_with_store(&root, &store, &mut None, &full, &options(&vcs), &mut progress, Some(&cancel)).unwrap();
        assert!(result.cancelled, "{result:?}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), before);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    });

    cases.check("zit_freshness_u1b_cancelled_named_sync_cannot_clear_commit_on_complete_index", move || {
        let tree = temp_tree("freshness-cancel-untrusted-dirty");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        let head = git(&root, &["rev-parse", "HEAD"]);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
        store.set_metadata(INDEXED_DIRTY_PATHS_KEY, "", 1).unwrap();
        let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
        let cancel = AtomicBool::new(true);
        let result = sync_project_with_store(&root, &store, &mut None, &named, &options(&vcs), &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled, "{result:?}");
        let commit = store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
        assert_eq!(commit, head);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    });

    cases.check("zit_freshness_u1b_a_no_row_named_sync_with_an_untrusted_set_records_no_commit_without_a_job", move || {
        let tree = temp_tree("freshness-finish-untrusted-dirty");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        let head = git(&root, &["rev-parse", "HEAD"]);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
        store.set_metadata(INDEXED_DIRTY_PATHS_KEY, "", 1).unwrap();
        let before = store.write_count().unwrap();
        let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
        let result = sync_project_with_store(&root, &store, &mut None, &named, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), before);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(String::new()));
    });
}
