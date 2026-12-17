use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_a_copy_names_the_siblings_revision_until_its_catch_up_finishes", move || {
        let cases: Vec<_> = ["fold", "whole-tree"].into_iter().map(|name| {
            (name, std::thread::spawn(move || {
                let (_tree, source, target) = worktrees(&format!("seed-mid-catch-up-{name}"));
                let vcs = ::ccvcslib::GitVcs::default();
                let options = ::index_types::IndexOptions { git: Some(&vcs), threads: 1, files_per_batch: 1, resolve: false, ..Default::default() };
                let source_head = git(&source, &["rev-parse", "HEAD"]);
                assert!(::index_project::build_project_index(&source, &database_path(&source), &options, Duration::ZERO, &mut |_| {}, None).unwrap().success, "{name}");
                let source_store = Store::open_reader(&database_path(&source)).unwrap();
                let source_count = source_store.write_count().unwrap();
                assert_eq!(source_store.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head.clone()), "{name}");
                source_store.close().unwrap();

                if name == "fold" {
                    git(&target, &["checkout", "-q", "-b", "target-branch"]);
                }
                write(&target, "file.rs", "pub fn target_revision() {}\n");
                if name == "fold" {
                    git(&target, &["add", "file.rs"]);
                    git(&target, &["commit", "-q", "-m", "target edit"]);
                } else {
                    // A changed scope selects the owned whole-tree path rather than a fold of the dirty file.
                    write(&target, PROJECT_CONFIG_FILENAME, "{}\n");
                }
                let target_head = git(&target, &["rev-parse", "HEAD"]);
                assert_eq!(target_head == source_head, name == "whole-tree", "{name}");
                seed_from_sibling(&target, &source, None, None).unwrap();
                let db = database_path(&target);
                let store = Store::open_writer(&db).unwrap();
                assert_eq!(store.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap(), Some(source_head.clone()), "{name}: seeded revision");
                assert_eq!(store.write_count().unwrap(), source_count, "{name}: seeded count");
                let mut mid_job = None;
                let mut progress = |_: &index_data::IndexProgress| {
                    if mid_job.is_none() {
                        let reader = Store::open_reader(&db).unwrap();
                        let completion = reader.completion().unwrap();
                        if completion == ::graph_data::IndexCompletion::Incomplete {
                            mid_job = Some((completion, reader.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap()));
                        }
                        reader.close().unwrap();
                    }
                };
                let result = ::index_overlay::sync_base(&target, &store, &mut None, &vcs, &options, &mut progress, None).unwrap();
                assert!(result.success && !result.cancelled, "{name}: {result:?}");
                assert!(mid_job.is_some(), "{name}: no progress event observed an incomplete job");
                assert_eq!(mid_job, Some((::graph_data::IndexCompletion::Incomplete, Some(source_head))), "{name}: mid-job revision");
                assert_eq!(store.completion().unwrap(), ::graph_data::IndexCompletion::Complete, "{name}");
                assert_eq!(store.metadata(::graph_data::status::INDEXED_AT_COMMIT_KEY).unwrap(), Some(target_head), "{name}");
                assert_eq!(store.write_count().unwrap(), source_count + 1, "{name}");
                store.close().unwrap();
                eprintln!("{name}: PASS");
            }))
        }).collect();
        let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    });

    cases.check("zit_seed_skips_nearer_overlay_for_full_sibling", move || {
        let (tree, far, target) = worktrees("seed-skips-near-overlay");
        index(&far);
        let store = Store::open_writer(&database_path(&far)).unwrap();
        store.set_metadata("fixture", "far-full-index", 1).unwrap();
        store.close().unwrap();
        git(&far, &["worktree", "add", "-q", "--detach", "../near"]);
        let near = tree.root.join("near");
        write(&near, "file.rs", "fn second_commit() {}\n");
        git(&near, &["add", "file.rs"]);
        git(&near, &["commit", "-q", "-m", "second"]);
        let second = git(&near, &["rev-parse", "HEAD"]);
        git(&target, &["checkout", "-q", "--detach", &second]);
        drop(LayeredStore::create(&database_path(&near), Box::new(Store::open_reader(&database_path(&far)).unwrap())).unwrap());
        assert!(is_initialized(&near));

        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root = target.to_str().unwrap();
        let reply = wire.request("seedWorktree", json!({ "projectPath": root }));
        assert_eq!(reply["result"], json!({ "kind": "seeded", "root": root }));
        assert_eq!(metadata(&target, "fixture").as_deref(), Some("far-full-index"));
        assert!(jobs.wait_ended_ok("seed", root));
        assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
        wire.close();
        serving.join().unwrap();
    });
}

pub(super) fn overlay_siblings(cases: &mut crate::Cases) {
    cases.check("zit_ensure_cold_builds_when_only_sibling_index_is_overlay", move || {
        let (tree, source, target) = worktrees("seed-overlay-only");
        let base = tree.root.join("base");
        std::fs::create_dir(&base).unwrap();
        index(&base);
        drop(LayeredStore::create(&database_path(&source), Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
        assert!(is_initialized(&source));

        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root = target.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")), "{:?}", jobs.all());
        assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
        assert!(jobs.wait_ended_ok("cold-build", root));
        assert!(jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))));
        wire.close();
        serving.join().unwrap();
    });

    cases.check("zit_ensure_cold_builds_when_sibling_overlay_is_another_version", move || {
        let (tree, source, target) = worktrees("seed-overlay-another-version");
        let base = tree.root.join("base");
        std::fs::create_dir(&base).unwrap();
        index(&base);
        drop(LayeredStore::create(&database_path(&source), Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
        assert_eq!(rusqlite::Connection::open(database_path(&source)).unwrap().execute(
            "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
            rusqlite::params![STORE_SCHEMA_VERSION - 1, STORE_KIT_ID],
        ).unwrap(), 1);
        assert!(is_initialized(&source));
        let error = Store::open_reader(&database_path(&source)).err();
        assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "{error:?}");

        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root = target.to_str().unwrap();
        let reply = wire.request("ensure", json!({ "projectPath": root }));
        assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
        assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")), "{:?}", jobs.all());
        assert!(jobs.wait_ended_ok("cold-build", root));
        wire.close();
        serving.join().unwrap();
    });
}
