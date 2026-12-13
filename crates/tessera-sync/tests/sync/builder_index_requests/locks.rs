use super::*;

pub(super) fn released_cases(cases: &mut crate::Cases) {
    for (name, operation) in [
        ("zit_init_releases_named_folder_locks", "init"),
        ("zit_index_releases_named_folder_locks", "index"),
        ("zit_remove_releases_named_folder_locks", "remove"),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            if operation != "init" {
                assert!(build(client, root, true, false).success);
            }
            if operation == "index" {
                assert_eq!(client.ensure_in(root, None, ALT), EnsureOutcome::Ready { root: root.into() });
                client.caught_up_in(root, ALT);
            }
            match operation {
                "init" => assert!(build(client, root, true, false).success),
                "index" => assert!(build(client, root, false, false).success),
                "remove" => assert!(client.remove_index_in(root, ALT).unwrap()),
                _ => unreachable!(),
            }
            let folder = repo.join("cg-alt");
            assert!(!folder.join("writer.pid").exists());
            assert!(!folder.join("rebuild.pid").exists());
            assert!(client.freshness_in(root, ALT).is_none());
            if operation == "remove" {
                assert!(!folder.exists());
            } else {
                assert!(folder.is_dir());
            }
        });
    }
}

pub(super) fn held_during_build_cases(cases: &mut crate::Cases) {
    for (name, init) in [
        ("zit_init_holds_named_writer_during_build", true),
        ("zit_index_holds_named_writer_during_build", false),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let state = tree.root.join("state");
            if !init {
                let guard = client(&state);
                assert!(build(guard.client.as_ref().unwrap(), root, true, false).success);
            }
            let mut options = client_options(&state, LIMIT);
            options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
            options.envs.push(("CCTING_BUILDER_COLD_BUILD_DELAY_MS".into(), "3600000".into()));
            let guard = TestClient::start(options);
            let client = guard.client.as_ref().unwrap();
            let pid = client.pid().unwrap();
            let (parked, writer) = std::thread::scope(|scope| {
                scope.spawn(|| {
                    if init {
                        let _ = client.init_in(root, ALT);
                    } else {
                        let _ = client.index_in(root, ALT, false);
                    }
                });
                let parked = crate::builder_process_support::wait_until(|| {
                    ::builder_folder::read_writer_lock_in(&repo, ALT, "rebuild.pid")
                        .is_some_and(|lock| lock.pid == pid)
                });
                let writer = ::builder_folder::read_writer_lock_in(&repo, ALT, "writer.pid").map(|lock| lock.pid);
                client.stop();
                (parked, writer)
            });
            assert!(parked, "build did not take the named rebuild lock");
            assert_eq!(writer, Some(pid), "writer must be held during the build");
        });
    }
}
