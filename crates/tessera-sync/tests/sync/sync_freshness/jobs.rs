use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_cold_build_finishes_before_the_search_stamp", move || {
        let tree = temp_tree("freshness-cold");
        let root = tree.root.join("repo");
        repository(&root);
        let head = git(&root, &["rev-parse", "HEAD"]);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        let mut first_storing = None;
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Storing && first_storing.is_none() {
                first_storing = Some(Store::open_reader(&db).unwrap().completion().unwrap());
            }
        };
        let result = build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut progress, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(first_storing, Some(IndexCompletion::Incomplete));
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), 1);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
        assert_eq!(store.metadata(::index_status::INDEX_STATE_KEY).unwrap().as_deref(), Some("complete"));
        assert!(store.metadata(::index_git::INDEXED_WITH_VERSION_KEY).unwrap().is_some());
        assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
    });

    cases.check("zit_whole_tree_sync_finishes_before_the_search_stamp", move || {
        let tree = temp_tree("freshness-sync");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let before = Store::open_reader(&db).unwrap().write_count().unwrap();
        let head = edit_and_commit(&root);
        let mut first_storing = None;
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Storing && first_storing.is_none() {
                first_storing = Some(Store::open_reader(&db).unwrap().completion().unwrap());
            }
        };
        let result = sync_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut progress, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(first_storing, Some(IndexCompletion::Incomplete));
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), before + 1);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
        assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
    });

    cases.check("zit_fold_in_finishes_one_job_on_the_base", move || {
        let tree = temp_tree("freshness-fold");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        assert!(sync_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(git(&root, &["rev-parse", "HEAD"])));
        let before = store.write_count().unwrap();
        let head = edit_and_commit(&root);
        let result = fold_in(&root, &store, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), before + 1);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
        assert!(store.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
    });

    cases.check("zit_catch_up_overlay_finishes_one_job_on_the_layer", move || {
        let tree = temp_tree("freshness-overlay");
        let root = tree.root.join("base");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let base = Store::open_reader(&db).unwrap();
        let before = base.write_count().unwrap();
        let worktree = tree.root.join("worktree");
        git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
        write(&worktree, "a.rs", "pub fn changed_in_worktree() {}\n");
        let (overlay, result) = catch_up_overlay(&tree.root.join("overlay.db"), Box::new(Store::open_reader(&db).unwrap()),
            &vcs, &worktree, false, &options(&vcs), &mut |_| {}, None).unwrap();
        let result = result.unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert!(overlay.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_in_worktree"));
        assert_eq!(overlay.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(overlay.write_count().unwrap(), 1);
        assert!(overlay.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
        drop(overlay);
        write(&worktree, "a.rs", "pub fn changed_again() {}\n");
        // A current layer with its scope unchanged runs no sync unless asked to refresh, as a builder sync job does.
        let (overlay, result) = catch_up_overlay(&tree.root.join("overlay.db"), Box::new(Store::open_reader(&db).unwrap()),
            &vcs, &worktree, true, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.unwrap().success);
        assert!(overlay.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_again"));
        assert_eq!(overlay.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(overlay.write_count().unwrap(), 2);
        assert_eq!(base.write_count().unwrap(), before);
    });
}
