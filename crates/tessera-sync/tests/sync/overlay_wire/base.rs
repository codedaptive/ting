use super::*;

pub(super) fn base_sync_cases(cases: &mut crate::Cases) {
    for (name, git) in [
        ("recorded_revision", true),
        ("no_revision", false),
    ] {
        cases.check(name, move || {
            let f = Fixture::new(name, git);
            let keep = f.base.file_by_path("keep.rs").unwrap();
            let head = land(&f.base_root);
            let vcs = GitVcs::default();
            let result = sync_base(&f.base_root, &f.base, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
            // seed_catch_up_fold asserts files_checked (fold versus whole-tree sync) and covers an uncommitted edit.
            assert!(result.success, "{result:?}");
            assert_eq!(result.added, ["add.rs"]);
            assert_eq!(result.modified, ["edit.rs"]);
            assert_eq!(result.removed, ["delete.rs"]);
            assert_eq!(f.base.file_by_path("keep.rs").unwrap(), keep);
            assert_eq!(f.base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
            let cold = Store::open_writer(&f._tree.root.join("cold.db")).unwrap();
            assert!(index_repo(&f.base_root, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
            assert_eq!(snapshot(&f.base), snapshot(&cold));
        });
    }
}

pub(super) fn moving_base_cases(cases: &mut crate::Cases) {
    for (name, key, value) in [
        ("empty_claim", INDEXED_AT_COMMIT_KEY, ""),
        ("fold_mark", FOLD_IN_KEY, "in-progress"),
    ] {
        cases.check(name, move || {
            let f = Fixture::new(name, true);
            let existing = database_path(&f.worktree);
            let layer = LayeredStore::create(&existing, f.base_reader()).unwrap();
            let vcs = GitVcs::default();
            let (handle, _) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
                &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
            drop(handle);
            let before = std::fs::read(&existing).unwrap();
            f.base.set_metadata(key, value, 1_000).unwrap();
            let result = catch_up_overlay(&existing, f.base_reader(), &vcs, &f.worktree, false, &options(&vcs), &mut |_| {}, None);
            assert!(matches!(result, Err(OverlayError::BaseMoving)));
            assert_eq!(std::fs::read(&existing).unwrap(), before);
            assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Stale));
            let missing = f._tree.root.join("missing.db");
            let result = catch_up_overlay(&missing, f.base_reader(), &vcs, &f.worktree, false, &options(&vcs), &mut |_| {}, None);
            assert!(matches!(result, Err(OverlayError::BaseMoving)));
            assert!(!missing.exists());
        });
    }
}
