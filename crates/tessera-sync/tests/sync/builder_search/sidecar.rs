use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_built_repository_is_searchable_and_a_sync_of_an_edit_and_a_delete_reaches_the_sidecar", move || {
        let tree = temp_tree("builder-search");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn apple() {}\n");
        write(&repo, "src/b.rs", "pub fn banana() {}\n");
        let root = repo.to_string_lossy().into_owned();
        let (mut wire, jobs, logs, serving) = service(&tree.root.join("state"));

        assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "building");
        assert!(jobs.wait_ended_ok("cold-build", &root), "the cold build ran: {:?}", jobs.all());
        let db = database_path(&repo);
        assert_eq!(search_sidecar_path(&db).parent(), db.parent(), "beside the index");
        assert!(search_sidecar_path(&db).is_file());
        assert_eq!(search_ids(&repo, "apple"), Some(vec![node_id(&repo, "src/a.rs", "apple")]));

        assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
        write(&repo, "src/a.rs", "pub fn apricot() {}\n");
        std::fs::remove_file(repo.join("src/b.rs")).unwrap();
        assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
        assert_eq!(search_ids(&repo, "apricot"), Some(vec![node_id(&repo, "src/a.rs", "apricot")]));
        assert_eq!(search_ids(&repo, "apple"), Some(vec![]), "the edit replaced the file's nodes");
        assert_eq!(search_ids(&repo, "banana"), Some(vec![]), "the deleted file's nodes are gone");
        assert!(logs.lock().unwrap().iter().all(|line| !line.contains("search sidecar")), "{:?}", logs.lock().unwrap());
        wire.close();
        serving.join().unwrap();
    });

    cases.check("rit_a_sidecar_that_cannot_be_opened_leaves_the_build_and_the_sync_done_with_the_warning_logged", move || {
        let tree = temp_tree("builder-search-blocked");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn apple() {}\n");
        // A folder where the sidecar file should be: SQLite cannot open it.
        std::fs::create_dir_all(search_sidecar_path(&database_path(&repo))).unwrap();
        let root = repo.to_string_lossy().into_owned();
        let (mut wire, jobs, logs, serving) = service(&tree.root.join("state"));

        wire.request("ensure", json!({ "projectPath": root }));
        assert!(jobs.wait_ended_ok("cold-build", &root), "the build is done: {:?}", jobs.all());
        assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
        write(&repo, "src/b.rs", "pub fn banana() {}\n");
        let synced = wire.request("sync", json!({ "root": root }));
        assert_eq!(synced["ok"], true, "{synced}");
        let store = Store::open_reader(&database_path(&repo)).unwrap();
        assert!(store.nodes_by_file("src/b.rs").unwrap().iter().any(|node| node.name == "banana"));
        let warned = format!("{root}: search sidecar:");
        let logs = logs.lock().unwrap().clone();
        assert!(logs.iter().filter(|line| line.starts_with(&warned)).count() >= 2, "the build's and the sync's: {logs:?}");
        wire.close();
        serving.join().unwrap();
    });

    cases.check("rit_a_sync_whose_delta_passes_the_writers_bound_compacts_the_sidecar", move || {
        let tree = temp_tree("builder-search-compact");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn apple() {}\n");
        let root = repo.to_string_lossy().into_owned();
        let (mut wire, logs, serving) = held(&tree.root.join("state"), &root);
        // More functions than the writer's floor for a compaction (1000 rows outside the base), in one new file.
        let body: String = (0..1_001).map(|i| format!("pub fn many{i}() {{}}\n")).collect();
        write(&repo, "src/many.rs", &body);
        assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
        assert_eq!(search_ids(&repo, "apple"), Some(vec![node_id(&repo, "src/a.rs", "apple")]));
        assert!(no_sidecar_warning(&logs), "{:?}", logs.lock().unwrap());
        wire.close();
        serving.join().unwrap();
        // The service has let its writer go; the sidecar's delta is back within its bound, and it keeps the index's
        // revision: a sync it then misses is still caught by the next hold's startup check.
        assert!(!SearchWriter::open(&database_path(&repo)).unwrap().needs_compact().unwrap());
        synced_without_sidecar(&repo, "src/b.rs", "banana");
        let (mut wire, _, serving) = held(&tree.root.join("state-2"), &root);
        assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
        let banana = node_id(&repo, "src/b.rs", "banana");
        assert_eq!(search_ids(&repo, "banana"), Some(vec![banana]), "rebuilt from the index");
        wire.close();
        serving.join().unwrap();
    });

    cases.check("rit_a_sidecar_whose_stamp_fell_behind_the_index_is_rebuilt_on_the_holds_first_sync", move || {
        let tree = temp_tree("builder-search-stale");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn apple() {}\n");
        let root = repo.to_string_lossy().into_owned();
        let (mut wire, _, serving) = held(&tree.root.join("state"), &root);
        wire.close();
        serving.join().unwrap();
        synced_without_sidecar(&repo, "src/b.rs", "banana");

        let (mut wire, logs, serving) = held(&tree.root.join("state-2"), &root);
        assert_eq!(wire.request("sync", json!({ "root": root }))["ok"], true);
        let banana = node_id(&repo, "src/b.rs", "banana");
        assert_eq!(search_ids(&repo, "banana"), Some(vec![banana]), "rebuilt from the index");
        assert!(no_sidecar_warning(&logs), "{:?}", logs.lock().unwrap());
        wire.close();
        serving.join().unwrap();
    });
}
