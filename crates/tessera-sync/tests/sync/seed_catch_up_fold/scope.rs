use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_seed_catch_up_syncs_the_uncommitted_edit_at_an_unmoved_head", move || {
        let tree = temp_tree("seed-catch-up-fold");
        let source = tree.root.join("source");
        let target = tree.root.join("target");
        for (path, body) in [
            ("edit.rs", "pub fn edit() {}\n"),
            ("one.rs", "pub fn one() {}\n"),
            ("two.rs", "pub fn two() {}\n"),
            ("three.rs", "pub fn three() {}\n"),
        ] {
            write(&source, path, body);
        }
        git(&source, &["init", "-q"]);
        write(&source, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
        git(&source, &["add", "."]);
        git(&source, &["commit", "-q", "-m", "fixture"]);
        let head = git(&source, &["rev-parse", "HEAD"]);
        let vcs = GitVcs::default();
        let source_store = Store::open_writer(&database_path(&source)).unwrap();
        assert!(index_repo(&source, &source_store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        source_store.close().unwrap();

        git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
        seed_from_sibling(&target, &source, None, None).unwrap();
        match_scope_files(&source, &target, &vcs);
        write(&target, "edit.rs", "pub fn edited() {}\n");

        let store = Store::open_writer(&database_path(&target)).unwrap();
        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, ["edit.rs"]);
        assert!(result.added.is_empty());
        assert!(result.removed.is_empty());
        // HEAD has not moved, so the catch-up is the whole-tree sync: it checks all four files and re-extracts the edit.
        assert_eq!(result.files_checked, 4, "files_checked={}, re-extracted={}", result.files_checked, result.extraction.files_discovered);
        assert_eq!(result.extraction.files_discovered, 1);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));

        let cold = Store::open_writer(&tree.root.join("cold.db")).unwrap();
        assert!(index_repo(&target, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        assert_eq!(files(&store), files(&cold));
        assert_eq!(answers(&store), answers(&cold));
    });

    cases.check("zit_seed_catch_up_a_dirty_gitignore_drops_the_rows_it_excludes", move || {
        let tree = temp_tree("seed-catch-up-ignore");
        let vcs = GitVcs::default();
        let store = seeded_store(&tree.root, &vcs);
        let target = tree.root.join("target");
        assert!(store.file_by_path("gen.rs").unwrap().is_some());
        write(&target, ".gitignore", "gen.rs\n");

        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(store.file_by_path("gen.rs").unwrap().is_none(), "excluded file remains indexed");
        assert_cold(&tree.root, &store, &vcs);
    });

    cases.check("zit_seed_catch_up_a_held_gitignore_reverted_folds_back", move || {
        let tree = temp_tree("seed-catch-up-ignore-revert");
        let vcs = GitVcs::default();
        let store = seeded_store(&tree.root, &vcs);
        let target = tree.root.join("target");
        write(&target, ".gitignore", "gen.rs\n");

        let first = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(first.success, "{first:?}");
        assert!(store.file_by_path("gen.rs").unwrap().is_none());
        assert_cold(&tree.root, &store, &vcs);

        std::fs::remove_file(target.join(".gitignore")).unwrap();
        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(store.file_by_path("gen.rs").unwrap().is_some());
        assert_cold(&tree.root, &store, &vcs);
    });

    cases.check("zit_seed_catch_up_a_committed_gitignore_drops_the_rows_it_excludes", move || {
        let tree = temp_tree("seed-catch-up-ignore-committed");
        let vcs = GitVcs::default();
        let store = seeded_store(&tree.root, &vcs);
        let target = tree.root.join("target");
        write(&target, ".gitignore", "gen.rs\n");
        git(&target, &["add", ".gitignore"]);
        git(&target, &["commit", "-q", "-m", "ignore generated file"]);
        let head = git(&target, &["rev-parse", "HEAD"]);

        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(store.file_by_path("gen.rs").unwrap().is_none());
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
        assert_cold(&tree.root, &store, &vcs);
    });
}
