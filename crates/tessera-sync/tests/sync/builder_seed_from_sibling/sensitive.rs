use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_sensitive_root_with_sibling_keeps_schema_index", move || {
        for op in ["ensure", "seedWorktree"] {
            let tree = temp_tree(&format!("sensitive-root-{op}"));
            let home = tree.root.join("home");
            let target = home.join(".ssh");
            let source = tree.root.join("sibling");
            std::fs::create_dir_all(&target).unwrap();
            git(&target, &["init", "-q"]);
            write(&target, "file.rs", "fn fixture() {}\n");
            git(&target, &["add", "."]);
            git(&target, &["commit", "-q", "-m", "fixture"]);
            git(&target, &["worktree", "add", "-q", "--detach", source.to_str().unwrap()]);
            index(&source);
            abandoned(&target);
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                options.home = Some(home.clone());
                options.env = Arc::new(|_: &str| None);
            });
            let reply = wire.request(op, json!({ "projectPath": target.to_str().unwrap() }));
            assert_eq!(reply["ok"], true, "{op}");
            if op == "ensure" {
                assert_eq!(reply["result"], json!({ "kind": "ready", "root": target.to_str().unwrap() }), "{op}");
            } else {
                assert_eq!(reply["result"]["kind"], "failed", "{op}");
                assert!(reply["result"]["message"].as_str().is_some_and(|message| !message.is_empty()), "{op}");
            }
            assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"), "{op}");
            wire.close();
            serving.join().unwrap();
            no_seed_or_cold_build(&jobs);
        }
    });

    cases.check("zit_ensure_holds_indexed_git_home_but_rejects_unbuilt_home", move || {
        for (name, has_index) in [("abandoned", true), ("unbuilt", false)] {
            let tree = temp_tree(&format!("git-home-{name}"));
            let home = tree.root.join("home");
            std::fs::create_dir(&home).unwrap();
            git(&home, &["init", "-q"]);
            write(&home, "file.rs", "fn fixture() {}\n");
            git(&home, &["add", "."]);
            git(&home, &["commit", "-q", "-m", "fixture"]);
            if has_index {
                abandoned(&home);
            }
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                options.home = Some(home.clone());
                options.env = Arc::new(|_: &str| None);
            });
            let root = home.to_str().unwrap();
            let reply = wire.request("ensure", json!({ "projectPath": root }));
            if has_index {
                assert_eq!(reply["result"], json!({ "kind": "ready", "root": root }), "{name}");
                assert_eq!(metadata(&home, "fixture").as_deref(), Some("abandoned"));
            } else {
                assert_eq!(reply["result"], json!({ "kind": "none", "worktree": root }), "{name}");
                assert!(!index_dir(&home).exists());
            }
            wire.close();
            serving.join().unwrap();
            no_seed_or_cold_build(&jobs);
        }
    });

    cases.check("zit_plain_root_under_an_unreadable_git_entry_answers_none", move || {
        let tree = temp_tree("plain-broken-git-entry");
        let root = tree.root.join("plain");
        let home = tree.root.join("home");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(&home).unwrap();
        std::fs::write(root.join(".git"), format!("gitdir: {}\n", tree.root.join("missing").display())).unwrap();
        let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
            options.home = Some(home.clone());
            options.env = Arc::new(|_: &str| None);
        });
        let reply = wire.request("ensure", json!({ "projectPath": root.to_str().unwrap() }));
        assert_eq!(reply["result"], json!({ "kind": "none" }));
        assert!(!index_dir(&root).exists());
        wire.close();
        serving.join().unwrap();
        assert!(!jobs.all().iter().any(|line| line.contains(" job start ")));
    });

    cases.check("zit_ensure_rejects_unbuilt_home_and_parent", move || {
        for (name, parent, reason) in [
            ("home", false, "your home directory"),
            ("parent", true, "a parent of your home directory"),
        ] {
            let tree = temp_tree(&format!("unbuilt-unsafe-{name}"));
            let root = tree.root.join("parent");
            let home = if parent { root.join("child") } else { root.clone() };
            std::fs::create_dir_all(&home).unwrap();
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                options.home = Some(home.clone());
                options.env = Arc::new(|_: &str| None);
            });
            let root_text = root.to_str().unwrap();
            let reply = wire.request("ensure", json!({ "projectPath": root_text }));
            assert_eq!(reply["result"], json!({ "kind": "none", "unbuilt": { "root": root_text, "unsafe": reason } }), "{name}");
            assert!(!index_dir(&root).exists(), "{name}");
            wire.close();
            serving.join().unwrap();
            no_seed_or_cold_build(&jobs);
        }
    });
}
