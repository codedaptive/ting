use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_init_keeps_schemaless_database_when_foreign_writer_holds_it", move || {
        let tree = temp_tree("builder-init-schemaless-foreign-writer");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let path = database_path(&repo);
        let folder = path.parent().unwrap();
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(&path, b"").unwrap();
        assert!(::store_location::has_schemaless_db(&repo));
        let foreign = ForeignProcess::start();
        foreign.lock(folder, "writer.pid");
        let lock_path = folder.join("writer.pid");
        let lock_before = std::fs::read(&lock_path).unwrap();
        let holder: ::host_lock::writer::WriterLockInfo = serde_json::from_slice(&lock_before).unwrap();
        let message = ::host_lock::writer::writer_lock_held_message(Some(&holder), &lock_path);
        let guard = client(&tree.root.join("state"));

        let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy());
        assert_eq!(answer, Err(WatchSyncError::LockUnavailable(message)));
        assert!(path.is_file(), "schemaless database was discarded");
        assert_eq!(std::fs::read(&path).unwrap(), b"");
        assert_eq!(std::fs::read(&lock_path).unwrap(), lock_before);
    });

    #[cfg(unix)]
    cases.check("zit_init_builds_home_with_a_real_file_error_and_releases_building", move || {
        use serde_json::json;

        let tree = temp_tree("builder-init-home-file-error");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let repo = std::fs::canonicalize(repo).unwrap();
        let root = repo.to_str().unwrap();
        std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o000)).unwrap();
        let (mut wire, _, serving) = crate::builder_service_support::in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(repo.clone());
        });

        let reply = wire.request("init", json!({ "root": root }));
        std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(reply["ok"], true, "{reply}");
        let answer: InitAnswer = serde_json::from_value(reply["result"].clone()).unwrap();
        let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
            panic!("expected a completed build: {answer:?}")
        };
        assert!(!schemaless_rebuilt);
        assert_eq!(build.files_errored, 1);
        assert!(build.success);
        assert_ne!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "building");
        wire.close();
        serving.join().unwrap();
    });

    cases.check("zit_index_rebuilds_a_held_root_and_answers_when_done", move || {
        let tree = temp_tree("builder-index-held");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = client(&tree.root.join("state"));
        let client = guard.client.as_ref().unwrap();
        hold(client, &root);
        assert_eq!(writer_pid(&repo), client.pid());
        write(&repo, "src/b.rs", "pub fn b() {}\n");

        let answer = client.index(&root, false).unwrap();
        assert!(answer.success);
        assert_eq!(answer.files_indexed, 2);
        assert!(has_file(&repo, "src/a.rs"));
        assert!(has_file(&repo, "src/b.rs"));
    });

    cases.check("zit_sync_reply_carries_the_full_sync_result", move || {
        let tree = temp_tree("builder-sync-result");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn old_a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = client(&tree.root.join("state"));
        let client = guard.client.as_ref().unwrap();
        hold(client, &root);
        write(&repo, "src/a.rs", "pub fn changed_a() {}\n");
        write(&repo, "src/b.rs", "pub fn b() {}\n");

        let answer = client.sync_result(&root).unwrap().expect("held root returns a sync result");
        assert!(answer.success);
        assert!(!answer.cancelled);
        assert_eq!(answer.modified, ["src/a.rs"]);
        assert_eq!(answer.added, ["src/b.rs"]);
        assert!(answer.removed.is_empty());
        assert!(answer.failed.is_empty());
        assert!(has_file(&repo, "src/b.rs"));
        let store = Store::open_reader(&database_path(&repo)).unwrap();
        assert!(!store.nodes_by_name("changed_a").unwrap().is_empty());
        assert!(store.nodes_by_name("old_a").unwrap().is_empty());
    });
}
