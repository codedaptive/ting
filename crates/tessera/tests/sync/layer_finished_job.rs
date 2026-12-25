// codechi:test zit
use std::sync::atomic::AtomicBool;

use ::builder::registry::{register_project, ProjectKind, RegisterOptions};
use ::index::overlay::{build_overlay, catch_up_overlay, finish_overlay, sync_base, OVERLAY_BUILD_KEY};
use ::index::{index_repo, NoSearchSink};
use ::repo_state::{GitVcs, Revision};
use ::store::{location::database_path, schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION}, IndexCompletion, LayeredStore, Store};

use crate::support::{git, options, temp_tree, write};

#[test]
fn zit_layer_has_finished_job_reads_the_layers_own_write_count() {
    let mut failed = Vec::new();
    for (name, expected) in [
        ("before-first-finish", false),
        ("after-build", true),
        ("after-sync", true),
        ("after-catch-up", true),
        ("during-full-rebuild", true),
        ("older-format-rebuild", false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(name);
            let root = tree.root.join("base");
            write(&root, "file.rs", "pub fn original() {}\n");
            git(&root, &["init", "-q"]);
            git(&root, &["add", "."]);
            git(&root, &["commit", "-q", "-m", "base"]);
            let worktree = tree.root.join("worktree");
            git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap()]);
            let state = tree.root.join("state");
            register_project(&state, &worktree, &RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some(root.to_string_lossy().into_owned()),
                ..Default::default()
            }).unwrap();
            let base_db = database_path(&root);
            let layer_db = database_path(&worktree);
            std::fs::create_dir_all(base_db.parent().unwrap()).unwrap();
            std::fs::create_dir_all(layer_db.parent().unwrap()).unwrap();
            let vcs = GitVcs::default();
            let base = Store::open_writer(&base_db).unwrap();
            assert!(index_repo(&root, &base, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success, "{name}");
            let commit = Revision(git(&root, &["rev-parse", "HEAD"]));
            if name == "during-full-rebuild" {
                write(&worktree, "own.rs", "pub fn own_before() {}\n");
            }
            let layer = LayeredStore::create(&layer_db, Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
            let cancel = AtomicBool::new(true);
            let cut_short = matches!(name, "before-first-finish" | "after-sync");
            let (layer, build) = build_overlay(
                layer, base.content_revision().unwrap(), &vcs, &worktree, &commit, &options(&vcs),
                &mut |_| {}, cut_short.then_some(&cancel),
            ).unwrap();
            if cut_short {
                assert!(build.cancelled, "{name}: {build:?}");
            } else {
                assert!(build.success, "{name}: {build:?}");
            }
            if name == "after-sync" {
                let sync = finish_overlay(&layer, &vcs, &worktree, &commit, &options(&vcs), &mut |_| {}, None).unwrap().unwrap();
                assert!(sync.success && !sync.cancelled, "{name}: {sync:?}");
            }
            drop(layer);
            if name == "after-catch-up" {
                let revision = base.content_revision().unwrap();
                write(&root, "file.rs", "pub fn changed() {}\n");
                git(&root, &["add", "file.rs"]);
                git(&root, &["commit", "-q", "-m", "move base"]);
                let sync = sync_base(&root, &base, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
                assert!(sync.success, "{name}: {sync:?}");
                assert_ne!(base.content_revision().unwrap(), revision, "{name}: base did not move");
                let (_, catch_up) = catch_up_overlay(
                    &layer_db, &|| Ok(Box::new(Store::open_reader(&base_db).unwrap())), &vcs, &worktree,
                    &options(&vcs), &mut |_| {}, None,
                ).unwrap();
                assert!(catch_up.is_some_and(|r| r.success && !r.cancelled), "{name}");
            }
            if name == "during-full-rebuild" {
                let raw = rusqlite::Connection::open(&layer_db).unwrap();
                let rows = || -> Vec<Vec<rusqlite::types::Value>> {
                    raw.prepare("SELECT * FROM nodes ORDER BY id").unwrap()
                        .query_map([], |row| (0..row.as_ref().column_count()).map(|i| row.get(i)).collect())
                        .unwrap().map(Result::unwrap).collect()
                };
                let before = rows();
                assert_eq!(raw.query_row("SELECT COUNT(*) FROM nodes WHERE name = 'own_before'", [], |row| row.get::<_, i64>(0)).unwrap(), 1, "{name}");
                write(&worktree, ".gitignore", "ignored.rs\n");
                let (layer, catch_up) = catch_up_overlay(
                    &layer_db, &|| Ok(Box::new(Store::open_reader(&base_db).unwrap())), &vcs, &worktree,
                    &options(&vcs), &mut |_| {}, Some(&cancel),
                ).unwrap();
                assert!(catch_up.is_some_and(|r| r.cancelled), "{name}: rebuild was not cancelled");
                assert_ne!(layer.own_metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"), "{name}");
                assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete, "{name}");
                assert_eq!(rows(), before, "{name}");
                assert!(!layer_db.parent().unwrap().join("rebuild").exists(), "{name}");
                drop(layer);
            }
            if name == "older-format-rebuild" {
                assert_eq!(rusqlite::Connection::open(&layer_db).unwrap().execute(
                    "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
                    rusqlite::params![STORE_SCHEMA_VERSION - 1, STORE_KIT_ID],
                ).unwrap(), 1, "{name}");
                assert!(Store::needs_rebuild(&layer_db), "{name}");
            }
            assert_eq!(::builder::layer_finished(&state, &worktree, None), expected, "{name}");
            assert_eq!(
                ::index::overlay::layer_has_finished_job(&layer_db, Some(Box::new(Store::open_reader(&base_db).unwrap()))),
                expected,
                "{name}"
            );
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
