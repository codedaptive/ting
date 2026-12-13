use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_named_change_is_fresh_on_return", move || {
        let tree = temp_tree("builder-sync-paths-fresh");
        let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
        write(&repo, "src/a.rs", "pub fn old_a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = TestClient::start(unwatched(&state));
        let client = guard.client.as_ref().unwrap();
        held(client, &root);

        write(&repo, "src/a.rs", "pub fn fresh_a() {}\n");
        assert_eq!(sync(client, &root, &["src/a.rs".into()]), Ok(PathsSync {
            accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1,
        }));
        let store = Store::open_reader(&database_path(&repo)).unwrap();
        assert!(store.nodes_by_name("fresh_a").unwrap().iter().any(|node| node.file_path == "src/a.rs"));
        assert!(store.nodes_by_name("old_a").unwrap().is_empty());
    });

    // A live watcher's sync may race the named request, but the store must be fresh when it returns.
    cases.check("zit_named_change_is_fresh_on_return_with_a_live_watcher", move || {
        let tree = temp_tree("builder-sync-paths-live-watcher");
        let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
        write(&repo, "src/a.rs", "pub fn old_a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = TestClient::start(client_options(&state, LIMIT));
        let client = guard.client.as_ref().unwrap();
        held(client, &root);
        assert!(wait_until(|| client.freshness(&root).is_some_and(|f| f.watching)), "the live watcher is on");

        write(&repo, "src/a.rs", "pub fn fresh_a() {}\n");
        let result = sync(client, &root, &["src/a.rs".into()]).unwrap();
        assert_eq!(result.accepted, vec!["src/a.rs"]);
        assert!(result.refused.is_empty());
        let store = Store::open_reader(&database_path(&repo)).unwrap();
        assert!(store.nodes_by_name("fresh_a").unwrap().iter().any(|node| node.file_path == "src/a.rs"));
        assert!(store.nodes_by_name("old_a").unwrap().is_empty());
    });

    cases.check("zit_unnamed_change_keeps_its_rows_and_hash", move || {
        let tree = temp_tree("builder-sync-paths-unnamed");
        let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
        write(&repo, "src/a.rs", "pub fn old_a() {}\n");
        write(&repo, "src/b.rs", "pub fn old_b() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = TestClient::start(unwatched(&state));
        let client = guard.client.as_ref().unwrap();
        held(client, &root);
        let store = Store::open_reader(&database_path(&repo)).unwrap();
        let before_nodes = store.nodes_by_file("src/b.rs").unwrap();
        let before_file = store.file_by_path("src/b.rs").unwrap().unwrap();
        assert!(before_nodes.iter().any(|node| node.name == "old_b"));
        drop(store);

        write(&repo, "src/a.rs", "pub fn fresh_a() {}\n");
        write(&repo, "src/b.rs", "pub fn fresh_b() {}\n");
        assert_eq!(sync(client, &root, &["src/a.rs".into()]), Ok(PathsSync {
            accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1,
        }));
        let store = Store::open_reader(&database_path(&repo)).unwrap();
        assert!(store.nodes_by_name("fresh_a").unwrap().iter().any(|node| node.file_path == "src/a.rs"));
        assert_eq!(store.nodes_by_file("src/b.rs").unwrap(), before_nodes);
        assert_eq!(store.file_by_path("src/b.rs").unwrap().unwrap(), before_file);
        assert!(store.nodes_by_name("fresh_b").unwrap().is_empty());
    });

    cases.check("zit_foreign_writer_refuses_and_starts_no_job", move || {
        let tree = temp_tree("builder-sync-paths-foreign");
        let (repo, state) = (tree.root.join("repo"), tree.root.join("second-state"));
        write(&repo, "src/a.rs", "pub fn old_a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let mut owner = OtherBuilder::start(&tree.root.join("first-state"));
        assert_eq!(owner.wire.request("ensure", serde_json::json!({ "projectPath": root }))["result"]["kind"], "ready");
        assert_eq!(owner.wire.request("caughtUp", serde_json::json!({ "root": root }))["ok"], true);
        assert_ne!(writer_pid(&repo), Some(std::process::id()));
        assert!(writer_pid(&repo).is_some());
        let guard = TestClient::start(unwatched(&state));
        let client = guard.client.as_ref().unwrap();
        assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });

        // No edit: the owner watches this repo and would sync one itself. The proof is the `LockUnavailable` answer and
        // no watch-sync job start in this builder's log.
        assert!(matches!(sync(client, &root, &["src/a.rs".into()]), Err(WatchSyncError::LockUnavailable(_))));
        assert!(!builder_log(&state).iter().any(|line| line.contains(" job start watch-sync ")));
    });
}
