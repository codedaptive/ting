use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_builder_catches_up_an_unrecorded_index_when_first_held", move || {
        let tree = temp_tree("freshness-unrecorded");
        let root = tree.root.join("repo");
        repository(&root);
        let db = database_path(&root);
        let store = Store::open_writer(&db).unwrap();
        let file = FileRecord { path: "a.rs".into(), content_hash: "old".into(), language: Language::Rust,
            size: 1, modified_at: 0, indexed_at: 1, node_count: 0, errors: None, generated: None };
        store.write_batch(&StoreBatch { files: &[file], ..StoreBatch::default() }).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
        store.close().unwrap();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root_text = root.to_string_lossy().into_owned();
        assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), 1);
        assert!(jobs.ended_ok("catch-up", &root_text));
        assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&format!(" job start catch-up {root_text}"))).count(), 1);
        wire.close();
        serving.join().unwrap();
    });

    cases.check("zit_a_failed_first_open_catch_up_is_queued_again_by_the_next_request", move || {
        // `caughtUp` only waits (it returns once the catch-up failed for good); the next `ensure` queues it again.
        {
            let next = "ensure";
            let tree = temp_tree("freshness-retry-failed-catch-up");
            let root = tree.root.join("repo");
            repository(&root);
            let db = database_path(&root);
            let vcs = GitVcs::default();
            assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
            let store = Store::open_writer(&db).unwrap();
            store.begin_index_job(1).unwrap();
            store.set_metadata(::graph_data::status::WRITE_COUNT_KEY, "not-a-count", 1).unwrap();
            store.close().unwrap();
            let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
            let root_text = root.to_string_lossy().into_owned();
            assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
            assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
            let start = format!(" job start catch-up {root_text}");
            let failed = format!(" job end catch-up {root_text} failed:");
            assert!(jobs.all().iter().any(|line| line.contains(&failed)), "{next}: {:?}", jobs.all());
            assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 1, "{next}");
            assert_eq!(Store::open_reader(&db).unwrap().completion().unwrap(), IndexCompletion::Incomplete);
            let store = Store::open_writer(&db).unwrap();
            store.set_metadata(::graph_data::status::WRITE_COUNT_KEY, "1", 1).unwrap();
            store.close().unwrap();
            assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 1, "{next}: unsolicited retry");
            assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
            assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 1, "{next}: caughtUp queued a retry");
            assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
            assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
            assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 2, "{next}: next request must start one catch-up");
            assert!(jobs.wait_ended_ok("catch-up", &root_text));
            let store = Store::open_reader(&db).unwrap();
            assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
            assert_eq!(store.write_count().unwrap(), 2);
            wire.close();
            serving.join().unwrap();
        }
    });

    cases.check("zit_a_branch_switch_is_caught_up_before_the_answer", move || {
        let tree = temp_tree("freshness-branch-switch");
        let root = tree.root.join("repo");
        repository(&root);
        git(&root, &["branch", "-M", "main"]);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        assert_eq!(freshness_snapshot(&db).1, 1);
        git(&root, &["checkout", "-q", "-b", "b"]);
        write(&root, "a.rs", "pub fn branch_a() {}\n");
        write(&root, "d.rs", "pub fn branch_d() {}\n");
        git(&root, &["rm", "-q", "b.rs"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "branch changes"]);
        let head = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["checkout", "-q", "main"]);
        git(&root, &["checkout", "-q", "b"]);

        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root_text = root.to_string_lossy().into_owned();
        assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        assert!(jobs.ended_ok("catch-up", &root_text));
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
        assert_eq!(store.write_count().unwrap(), 2);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        for (path, present, absent) in [("a.rs", Some("branch_a"), Some("old_a")), ("d.rs", Some("branch_d"), None), ("b.rs", None, Some("old_b"))] {
            let nodes = store.nodes_by_file(path).unwrap();
            if let Some(name) = present { assert!(nodes.iter().any(|node| node.name == name), "{path} missing {name}"); }
            if let Some(name) = absent { assert!(!nodes.iter().any(|node| node.name == name), "{path} still has {name}"); }
        }
        wire.close();
        serving.join().unwrap();
    });
}
