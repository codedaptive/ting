use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_no_auto_seed_preserves_worktrees", move || {
        // Only "1" disables the auto-seed (fork seed.ts:151-153): with "0" the unbuilt worktree is seeded from its sibling.
        for (name, knob) in [("abandoned", "1"), ("unbuilt", "1"), ("healthy", "1"), ("knob-off", "0")] {
            let (tree, source, target) = worktrees(&format!("no-auto-seed-{name}"));
            index(&source);
            match name {
                "abandoned" => abandoned(&target),
                "healthy" => index(&target),
                _ => {},
            }
            let home = tree.root.join("home");
            std::fs::create_dir(&home).unwrap();
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                options.home = Some(home.clone());
                options.env = Arc::new(move |key| match key {
                    "CCTING_NO_AUTO_SEED" => Some(knob.to_owned()),
                    _ => None,
                });
            });
            let reply = wire.request("ensure", json!({ "projectPath": target.to_str().unwrap() }));
            match name {
                "abandoned" => {
                    assert_eq!(reply["result"], json!({ "kind": "ready", "root": target.to_str().unwrap() }), "{name}");
                    assert_eq!(metadata(&target, "fixture").as_deref(), Some("abandoned"), "{name}");
                }
                "unbuilt" => {
                    assert_eq!(reply["result"], json!({ "kind": "none" }), "{name}");
                    assert!(!index_dir(&target).exists(), "{name}");
                }
                "healthy" => {
                    assert_eq!(reply["result"], json!({ "kind": "ready", "root": target.to_str().unwrap() }), "{name}");
                    assert_eq!(metadata(&target, "fixture").as_deref(), Some("value"), "{name}");
                }
                "knob-off" => {
                    let root = target.to_str().unwrap();
                    assert!(reply["result"] == json!({ "kind": "ready", "root": root })
                        || reply["result"] == json!({ "kind": "building", "root": root }), "{name}: {reply}");
                    assert!(jobs.wait_ended_ok("seed", root), "{name}");
                }
                _ => unreachable!(),
            }
            if matches!(name, "healthy" | "knob-off") {
                assert!(jobs.wait_ended_ok("catch-up", target.to_str().unwrap()), "{name}: {:?}", jobs.all());
            }
            wire.close();
            serving.join().unwrap();
            if knob == "1" {
                no_seed_or_cold_build(&jobs);
            }
        }
    });

    cases.check("zit_seeded_worktree_catches_up_its_edit", move || {
        let cases: Vec<_> = ["ensure", "seedWorktree"].into_iter().map(|op| {
            (op, std::thread::spawn(move || {
                let tree = temp_tree(&format!("seed-catch-up-{op}"));
                let source = tree.root.join("source");
                let target = tree.root.join("target");
                std::fs::create_dir(&source).unwrap();
                git(&source, &["init", "-q"]);
                write(&source, "lib.rs", "pub fn fixture_one() {}\n");
                git(&source, &["add", "."]);
                git(&source, &["commit", "-q", "-m", "fixture"]);
                let logs = Arc::new(Mutex::new(Vec::<String>::new()));
                let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                    let logs = logs.clone();
                    options.log = Arc::new(move |line: &str| logs.lock().unwrap().push(line.to_owned()));
                });
                let source_root = source.to_str().unwrap();
                assert_eq!(wire.request("ensure", json!({ "projectPath": source_root }))["ok"], true, "{op}");
                assert!(jobs.wait_ended_ok("cold-build", source_root), "{op}: source cold build: {:?}, {:?}", jobs.all(), logs.lock().unwrap());
                git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
                write(&target, "lib.rs", "pub fn fixture_one() {}\npub fn seeded_worktree_marker() {}\n");
                let root = target.to_str().unwrap();
                assert_eq!(wire.request(op, json!({ "projectPath": root }))["ok"], true, "{op}");
                // Both requests hold the seeded root, and its catch-up follows the hold. The `ensure` row sends a second
                // `ensure` in place of the parity scenario's fresh status call
                // (`crates/tessera/tests/parity/scenarios/worktree-copy.sh:41-42`); the `seedWorktree` row waits for the
                // catch-up with no further request.
                if op == "ensure" {
                    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["ok"], true, "{op}");
                }
                assert!(jobs.wait_ended_ok("catch-up", root), "{op}: catch-up did not end ok\njob lines: {:#?}\ndiagnostic lines: {:#?}", jobs.all(), logs.lock().unwrap());
                assert!(jobs.ended_ok("seed", root), "{op}: {:?}", jobs.all());
                assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))), "{op}: {:?}", jobs.all());
                assert!(!Store::open_reader(&database_path(&target)).unwrap().nodes_by_name("seeded_worktree_marker").unwrap().is_empty(), "{op}: target missing edited symbol");
                assert!(Store::open_reader(&database_path(&source)).unwrap().nodes_by_name("seeded_worktree_marker").unwrap().is_empty(), "{op}: source contains target edit");
                wire.close();
                serving.join().unwrap();
                eprintln!("{op}: PASS");
            }))
        }).collect();
        let failed: Vec<_> = cases.into_iter().filter_map(|(op, case)| case.join().err().map(|_| op)).collect();
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    });

    cases.check("zit_done15_seed_keeps_sibling_state_until_catch_up", move || {
        let (_tree, source, target) = worktrees("seed-state-before-catch-up");
        let vcs = ::ccvcslib::GitVcs::default();
        let options = ::index_types::IndexOptions { git: Some(&vcs), threads: 1, files_per_batch: 1, resolve: false, ..Default::default() };
        let source_head = git(&source, &["rev-parse", "HEAD"]);
        assert!(::index_project::build_project_index(&source, &database_path(&source), &options, Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let source_store = Store::open_reader(&database_path(&source)).unwrap();
        let source_count = source_store.write_count().unwrap();
        assert_eq!(source_store.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head.clone()));
        assert_eq!(source_count, 1);
        source_store.close().unwrap();

        write(&target, "file.rs", "pub fn target_revision() {}\n");
        git(&target, &["add", "file.rs"]);
        git(&target, &["commit", "-q", "-m", "target edit"]);
        let target_head = git(&target, &["rev-parse", "HEAD"]);
        assert_ne!(source_head, target_head);

        seed_from_sibling(&target, &source, None, None).unwrap();
        let seeded = Store::open_reader(&database_path(&target)).unwrap();
        assert_eq!(seeded.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head));
        assert_eq!(seeded.write_count().unwrap(), source_count);
        seeded.close().unwrap();

        let result = ::index_project::sync_project_index(&target, &database_path(&target), &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        let caught_up = Store::open_reader(&database_path(&target)).unwrap();
        assert_eq!(caught_up.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap(), Some(target_head));
        assert_eq!(caught_up.write_count().unwrap(), source_count + 1);
        assert!(!caught_up.nodes_by_name("target_revision").unwrap().is_empty());
    });
}
