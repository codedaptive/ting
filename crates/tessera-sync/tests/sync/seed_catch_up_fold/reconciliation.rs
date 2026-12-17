use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_done15_seed_catch_up_closes_a_left_over_incomplete_mark", move || {
        for (name, path, body, incomplete_mark) in [
            ("a .gitignore fold closes a leftover indexing state", ".gitignore", "gen.rs\n", false),
            ("an incomplete mark left set is cleared by the whole-tree sync", "edit.rs", "pub fn edited() {}\n", true),
        ] {
            let tree = temp_tree(&format!("seed-catch-up-state-{path}"));
            let vcs = GitVcs::default();
            let store = seeded_store(&tree.root, &vcs);
            let target = tree.root.join("target");
            if incomplete_mark {
                store.begin_index_job(1).unwrap();
            }
            store.set_metadata(INDEX_STATE_KEY, "indexing", 1).unwrap();
            write(&target, path, body);

            let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
            assert!(result.success, "{name}: {result:?}");
            assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some("complete"), "{name}");
            assert_eq!(store.completion().unwrap(), IndexCompletion::Complete, "{name}");
        }
    });

    cases.check("zit_seed_catch_up_heals_a_zero_node_row_on_the_fold_path", move || {
        let tree = temp_tree("seed-catch-up-heal");
        let vcs = GitVcs::default();
        let store = seeded_store(&tree.root, &vcs);
        let target = tree.root.join("target");
        let before = store.file_by_path("one.rs").unwrap().unwrap();
        assert!(!store.nodes_by_file("one.rs").unwrap().is_empty());
        store.delete_file_rows("one.rs").unwrap();
        let wiped = ::shared_model::FileRecord { node_count: 0, errors: None, ..before };
        store.write_batch(&StoreBatch { files: &[wiped], ..StoreBatch::default() }).unwrap();
        write(&target, "edit.rs", "pub fn edited() {}\n");
        // A commit moves HEAD off the seeded revision, so the catch-up folds rather than syncing the whole tree.
        git(&target, &["commit", "-q", "-am", "edit"]);

        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(result.files_checked < 4, "fold checked the whole tree: {result:?}");
        assert!(!store.nodes_by_file("one.rs").unwrap().is_empty(), "wiped file was not re-extracted");
        assert_cold(&tree.root, &store, &vcs);
    });

    cases.check("zit_seed_catch_up_a_reverted_edit_syncs_back_to_the_cold_answers", move || {
        let tree = temp_tree("seed-catch-up-revert");
        let vcs = GitVcs::default();
        let store = seeded_store(&tree.root, &vcs);
        let target = tree.root.join("target");
        write(&target, "edit.rs", "pub fn edited() {}\n");
        let first = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(first.success, "{first:?}");
        assert_eq!(first.modified, ["edit.rs"]);

        let edit = target.join("edit.rs");
        let modified = std::fs::metadata(&edit).unwrap().modified().unwrap();
        write(&target, "edit.rs", "pub fn edit() {}\n");
        std::fs::File::options().write(true).open(&edit).unwrap().set_modified(modified + Duration::from_secs(3600)).unwrap();
        assert!(git(&target, &["status", "--porcelain"]).is_empty());
        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, ["edit.rs"], "only the reverted file is extracted again: {result:?}");
        assert_cold(&tree.root, &store, &vcs);
    });
}
