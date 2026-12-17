use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_overlay_build_writes_only_the_changed_files", move || {
        let tree = temp_tree("overlay-build");
        let root = tree.root.join("base");
        repository(&root);
        let vcs = GitVcs::default();
        let base = build(&root, &tree.root.join("base.db"), &vcs);
        let commit = git(&root, &["rev-parse", "HEAD"]);
        assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(commit.clone()));
        let before = snapshot(&base);
        let revision = base.content_revision().unwrap();
        let keep = base.file_by_path("keep.rs").unwrap();
        let worktree = tree.root.join("worktree");
        git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
        land(&worktree);
        write(&worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
        let layer = LayeredStore::create(&tree.root.join("overlay.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let base_commit = Revision(commit);
        let (handle, result) = build_overlay(layer, revision, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.added, ["add.rs"]);
        assert_eq!(result.modified, ["dirty.rs", "edit.rs"]);
        assert_eq!(result.removed, ["delete.rs"]);
        assert!(handle.file_by_path("add.rs").unwrap().is_some());
        assert!(handle.file_by_path("delete.rs").unwrap().is_none());
        assert_eq!(handle.file_by_path("keep.rs").unwrap(), keep);
        assert_ne!(base.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"), "the resolved base owes no synthesis");
        assert_eq!(handle.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("0"), "a resolving sync on an overlay runs the synthesis it owes");
        assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
        let overlay_revision = handle.revision().unwrap();
        assert!(finish_overlay(&handle, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap().is_none());
        assert_eq!(handle.revision().unwrap(), overlay_revision);
        assert_eq!(snapshot(&base), before);
        assert_eq!(base.content_revision().unwrap(), revision);
    });

    cases.check("zit_overlay_build_stopped_partway_is_finished_by_finish_overlay", move || {
        let tree = temp_tree("overlay-build-interrupted");
        let root = tree.root.join("base");
        repository(&root);
        let vcs = GitVcs::default();
        let base = build(&root, &tree.root.join("base.db"), &vcs);
        let base_commit = Revision(git(&root, &["rev-parse", "HEAD"]));
        let before = snapshot(&base);
        let revision = base.content_revision().unwrap();
        let worktree = tree.root.join("worktree");
        git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
        land(&worktree);
        write(&worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
        let layer = LayeredStore::create(&tree.root.join("interrupted.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let cancel = AtomicBool::new(false);
        let mut progress = |p: &IndexProgress| {
            if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let (handle, result) = build_overlay(layer, revision, &vcs, &worktree, &base_commit, &options(&vcs), &mut progress, Some(&cancel)).unwrap();
        assert!(cancel.load(Ordering::SeqCst), "the first file was not written");
        assert!(result.cancelled, "{result:?}");
        assert_eq!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
        let result = finish_overlay(&handle, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap().unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
        let fresh = LayeredStore::create(&tree.root.join("fresh.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (fresh, result) = build_overlay(fresh, revision, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(snapshot(&handle), snapshot(&fresh));
        assert_eq!(snapshot(&base), before);
    });

    cases.check("zit_overlay_restat_keeps_base_content", move || {
        let tree = temp_tree("overlay-restat");
        let root = tree.root.join("base");
        repository(&root);
        let vcs = GitVcs::default();
        let base = build(&root, &tree.root.join("base.db"), &vcs);
        let before = base.file_by_path("keep.rs").unwrap().unwrap();
        let nodes = base.nodes_by_file("keep.rs").unwrap();
        assert!(!nodes.is_empty());
        let snapshot_before = snapshot(&base);
        let revision = base.content_revision().unwrap();
        let handle = LayeredStore::create(&tree.root.join("overlay.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap().into_store();
        let modified_at = 1_500_000_000_000;
        assert_ne!(before.modified_at, modified_at);
        std::fs::File::options().write(true).open(root.join("keep.rs")).unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(1_500_000_000)).unwrap();
        let changes = ChangeSet { changed: vec!["keep.rs".into()], ..ChangeSet::default() };
        let opts = IndexOptions { resolve: false, git: None, ..options(&vcs) };
        let result = sync_paths(&root, &handle, &changes, &opts, None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(), "{result:?}");
        assert_eq!(handle.file_by_path("keep.rs").unwrap().unwrap(), ::shared_model::FileRecord { modified_at, ..before });
        assert_eq!(handle.nodes_by_file("keep.rs").unwrap(), nodes);
        assert_eq!(snapshot(&base), snapshot_before);
        assert_eq!(base.content_revision().unwrap(), revision);
    });

    cases.check("zit_fold_in_updates_only_the_landed_files", move || {
        let tree = temp_tree("fold-in");
        let root = tree.root.join("base");
        repository(&root);
        let vcs = GitVcs::default();
        let base = build(&root, &tree.root.join("base.db"), &vcs);
        let unchanged: Vec<_> = ["dirty.rs", "keep.rs"].iter().map(|path| {
            (path, base.file_by_path(path).unwrap(), base.nodes_by_file(path).unwrap())
        }).collect();
        let head = land(&root);
        let result = fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.added, ["add.rs"]);
        assert_eq!(result.modified, ["edit.rs"]);
        assert_eq!(result.removed, ["delete.rs"]);
        for (path, record, nodes) in unchanged {
            assert_eq!(base.file_by_path(path).unwrap(), record);
            assert_eq!(base.nodes_by_file(path).unwrap(), nodes);
        }
        let cold = build(&root, &tree.root.join("cold.db"), &vcs);
        assert_eq!(snapshot(&base), snapshot(&cold));
        assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
        assert_eq!(indexed_dirty_paths(&base, &head).unwrap(), Some(vec![]));
        assert!(base.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
        assert!(fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().is_none());
    });
}
