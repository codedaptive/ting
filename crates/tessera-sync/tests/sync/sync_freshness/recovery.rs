use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_cancelled_sync_is_incomplete_and_named_sync_recovers_the_whole_tree", move || {
        let tree = temp_tree("freshness-cancel");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        // One more empty finish, so `before` is the write count of a finished index.
        store.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
        let before = store.write_count().unwrap();
        edit_and_commit(&root);
        let cancel = AtomicBool::new(false);
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Storing && p.total > 0 && p.current == 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
        let mut search = None;
        let result = sync_project_with_store(&root, &store, &mut search, &full, &options(&vcs), &mut progress, Some(&cancel)).unwrap();
        assert!(cancel.load(Ordering::SeqCst) && result.cancelled, "{result:?}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        assert_eq!(store.write_count().unwrap(), before);
        // The named path differs from whichever file the interrupted job stored first.
        let first = ["a.rs", "b.rs", "c.rs"].into_iter().find(|path| {
            store.nodes_by_file(path).unwrap().iter().any(|node| node.name.starts_with("new_"))
        }).unwrap();
        let other = if first == "c.rs" { "b.rs" } else { "c.rs" };
        let named = ChangeSet { changed: vec![other.into()], ..ChangeSet::default() };
        let result = sync_project_with_store(&root, &store, &mut search, &named, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), before + 1);
        for (path, name) in [("a.rs", "new_a"), ("b.rs", "new_b"), ("c.rs", "new_c")] {
            assert!(store.nodes_by_file(path).unwrap().iter().any(|node| node.name == name), "{path} missing {name}");
        }
    });

    cases.check("zit_a_named_sync_on_an_unrecorded_index_checks_the_whole_tree", move || {
        let tree = temp_tree("freshness-unrecorded-named");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let store = Store::open_writer(&database_path(&root)).unwrap();
        let files: Vec<_> = ["a.rs", "b.rs", "c.rs"].into_iter().map(|path| FileRecord {
            path: path.into(), content_hash: "old".into(), language: Language::Rust,
            size: 1, modified_at: 0, indexed_at: 1, node_count: 0, errors: None, generated: None,
        }).collect();
        store.write_batch(&StoreBatch { files: &files, ..StoreBatch::default() }).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
        let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
        let mut first_completion = None;
        let mut progress = |_: &IndexProgress| {
            if first_completion.is_none() {
                first_completion = Some(store.own_completion().unwrap());
            }
        };
        let result = sync_project_with_store(&root, &store, &mut None, &named, &options(&vcs), &mut progress, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(first_completion, Some(IndexCompletion::Incomplete));
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        for (path, name) in [("b.rs", "old_b"), ("c.rs", "old_c")] {
            assert!(store.nodes_by_file(path).unwrap().iter().any(|node| node.name == name), "{path} missing {name}");
        }
    });

    cases.check("zit_freshness_u1b_an_idle_named_sync_with_git_leaves_the_revision", move || {
        let tree = temp_tree("freshness-idle-named");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        let revision = store.revision().unwrap();
        let write_count = store.write_count().unwrap();
        let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
        let mut search = SearchWriter::open(&db).unwrap();
        let result = ::index_engine::sync_paths(&root, &store, &named, &options(&vcs), None, &mut search, &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(store.revision().unwrap(), revision);
        assert_eq!(store.write_count().unwrap(), write_count);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    });
}
