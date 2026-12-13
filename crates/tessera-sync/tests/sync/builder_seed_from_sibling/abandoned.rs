use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    for (name, has_sibling, operation, outcome) in [
        ("abandoned-ensure-keep", true, "ensure", "ready"),
        ("abandoned-explicit-keep", true, "seedWorktree", "alreadyIndexed"),
        ("abandoned-ensure-keep-no-sibling", false, "ensure", "ready"),
        ("abandoned-explicit-no-sibling", false, "seedWorktree", "alreadyIndexed"),
    ] {
        cases.check(name, move || {
            let (tree, source, target) = worktrees(name);
            if has_sibling { index(&source); }
            abandoned(&target);
            let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
            let root = target.to_str().unwrap();
            let reply = wire.request(operation, json!({ "projectPath": root }));
            assert_eq!(reply["result"], json!({ "kind": outcome, "root": root }));
            assert!(database_path(&target).is_file());
            assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
            if operation == "ensure" {
                assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
            } else if !has_sibling {
                assert_eq!(metadata(&target, ::index_status::INDEX_STATE_KEY).as_deref(), Some("indexing"));
                assert!(!jobs.all().iter().any(|line| line.contains(" job start ")));
            }
            no_seed_or_cold_build(&jobs);
            wire.close();
            serving.join().unwrap();
        });
    }

    cases.check("zit_abandoned_root_another_process_rebuilds_is_kept", move || {
        let (tree, source, target) = worktrees("abandoned-rebuilding");
        index(&source);
        abandoned(&target);
        let other = TestChild(Command::new("sleep").arg("600").spawn().unwrap());
        let lock = ::host_lock::writer::writer_pid_path(&target, ::host_lock::writer::REBUILD_LOCK_FILE);
        std::fs::write(lock, json!({ "pid": other.0.id(), "mode": "rebuild" }).to_string()).unwrap();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root = target.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
        assert!(database_path(&target).is_file());
        assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
        no_seed_or_cold_build(&jobs);
        wire.close();
        serving.join().unwrap();
    });

    cases.check("zit_abandoned_plain_directory_is_kept", move || {
        let tree = temp_tree("abandoned-plain");
        let target = tree.root.join("plain");
        std::fs::create_dir(&target).unwrap();
        abandoned(&target);
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root = target.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }));
        assert!(database_path(&target).is_file());
        assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"));
        no_seed_or_cold_build(&jobs);
        wire.close();
        serving.join().unwrap();
    });

    cases.check("zit_abandoned_parent_index_is_kept", move || {
        let tree = temp_tree("abandoned-parent");
        let parent = tree.root.join("parent");
        std::fs::create_dir(&parent).unwrap();
        git(&parent, &["init", "-q"]);
        write(&parent, "file.rs", "fn fixture() {}\n");
        git(&parent, &["add", "."]);
        git(&parent, &["commit", "-q", "-m", "fixture"]);
        git(&parent, &["worktree", "add", "-q", "--detach", "wt"]);
        abandoned(&parent);
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let reply = wire.request("ensure", json!({ "projectPath": parent.join("wt").to_str().unwrap() }));
        assert_eq!(reply["result"], json!({ "kind": "ready", "root": parent.to_str().unwrap() }));
        assert_eq!(metadata(&parent, "fixture").as_deref(), Some("abandoned"));
        no_seed_or_cold_build(&jobs);
        wire.close();
        serving.join().unwrap();
    });
}

pub(super) fn schemaless(cases: &mut crate::Cases) {
    cases.check("zit_abandoned_schemaless_ensure_replaces_index", move || {
        for has_sibling in [false, true] {
            let (tree, source, target) = worktrees(&format!("abandoned-schemaless-{has_sibling}"));
            if has_sibling { index(&source); }
            abandoned(&target);
            std::fs::write(database_path(&target), []).unwrap();
            let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
            let root = target.to_str().unwrap();
            let reply = wire.request("ensure", json!({ "projectPath": root }));
            let kind = if has_sibling { "seed" } else { "cold-build" };
            assert!(reply["result"] == json!({ "kind": "building", "root": root })
                || (has_sibling && reply["result"] == json!({ "kind": "ready", "root": root })), "{kind}: {reply}");
            assert!(jobs.wait_ended_ok(kind, root), "{kind}: {:?}", jobs.all());
            if has_sibling { assert_eq!(metadata(&target, "fixture").as_deref(), Some("value")); }
            wire.close();
            serving.join().unwrap();
        }
    });
}
