use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_a_folded_one_file_catch_up_leaves_the_sidecar_stamped_and_a_reopen_does_not_rebuild", move || {
        let tree = temp_tree("sidecar-fold");
        let root = tree.root.join("repo");
        indexed_repo(&root);
        let before = base_files(&root);
        assert!(!before.is_empty());
        write(&root, "edit.rs", "pub fn edited() {}\n");
        // Committed, so HEAD moves and the catch-up folds the one landed file; at an unmoved HEAD it is the whole-tree sync.
        git(&root, &["commit", "-q", "-am", "edit"]);

        let db = database_path(&root);
        let store = Store::open_writer(&db).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), resolve: false, ..IndexOptions::default() };
        let (mut search, warning) = open_hold_search(&store, &db);
        assert!(warning.is_none(), "{warning:?}");
        let result = sync_base(&root, &store, &mut search, &vcs, &options, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, ["edit.rs"]);
        assert!(result.added.is_empty() && result.removed.is_empty());
        assert_eq!(result.files_checked, 1);
        assert_eq!(result.extraction.files_discovered, 1);
        assert_eq!(base_files(&root), before, "catch-up rebuilt the sidecar");
        assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()), "fold stamp");

        drop(search);
        let (reopened, warning) = open_hold_search(&store, &db);
        assert!(warning.is_none(), "{warning:?}");
        assert!(reopened.is_some());
        assert_eq!(base_files(&root), before, "reopening rebuilt the sidecar");

        let builder_root = tree.root.join("builder-repo");
        indexed_repo(&builder_root);
        let builder_before = base_files(&builder_root);
        assert!(!builder_before.is_empty());
        write(&builder_root, "edit.rs", "pub fn edited() {}\n");
        let root_text = builder_root.to_str().unwrap();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let reply = wire.request("ensure", json!({ "projectPath": root_text }));
        assert_eq!(reply["result"]["kind"], "ready", "{reply}");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        assert!(jobs.wait_ended_ok("catch-up", root_text), "{:?}", jobs.all());
        wire.close();
        serving.join().unwrap();
        let builder_db = database_path(&builder_root);
        let builder_store = Store::open_reader(&builder_db).unwrap();
        assert!(!builder_store.nodes_by_name("edited").unwrap().is_empty());
        assert_eq!(base_files(&builder_root), builder_before, "builder catch-up rebuilt the sidecar");
        assert_eq!(
            SearchWriter::open(&builder_db).unwrap().stamped().unwrap(),
            Some(builder_store.content_revision().unwrap())
        );
    });
}

pub(super) fn seeded(cases: &mut crate::Cases) {
    cases.check("zit_a_seeded_worktrees_first_catch_up_does_not_rebuild_the_sidecar", move || {
        let tree = temp_tree("sidecar-seed");
        let source = tree.root.join("source");
        let target = tree.root.join("target");
        indexed_repo(&source);
        let before = base_files(&source);
        assert!(!before.is_empty());
        git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
        seed_from_sibling(&target, &source, None, None).unwrap();
        assert!(search_sidecar_path(&database_path(&target)).is_file(), "seed did not copy the sidecar");
        assert_eq!(base_files(&target), before, "seed did not copy the sidecar base");
        write(&target, "edit.rs", "pub fn edited() {}\n");

        let root = target.to_str().unwrap();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        assert_eq!(reply["result"]["kind"], "ready", "{reply}");
        assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        wire.close();
        serving.join().unwrap();

        let db = database_path(&target);
        let store = Store::open_reader(&db).unwrap();
        assert!(!store.nodes_by_name("edited").unwrap().is_empty());
        assert_eq!(base_files(&target), before, "first catch-up rebuilt the sidecar");
        assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
    });
}
