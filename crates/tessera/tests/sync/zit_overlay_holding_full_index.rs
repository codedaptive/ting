// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use ::store::{location::database_path, schema::STORE_KIT_ID, Store, StoreError};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

macro_rules! full_index_case {
    ($name:ident, $version:expr) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let base = tree.root.join("base");
            let layer = tree.root.join("layer");
            let state = tree.root.join("state");
            write(&base, "file.rs", "pub fn base() {}\n");
            git(&base, &["init", "-q"]);
            git(&base, &["add", "."]);
            git(&base, &["commit", "-q", "-m", "fixture"]);
            git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
            let vcs = GitVcs::default();
            let store = Store::open_writer(&database_path(&base)).unwrap();
            let options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
            assert!(::index::index_repo(&base, &store, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
            store.close().unwrap();
            register_project_over(&state, &layer, &RegisterOptions {
                base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
            }, &vcs).unwrap();
            let db = database_path(&layer);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::copy(database_path(&base), &db).unwrap();
            if let Some(version) = $version {
                let connection = rusqlite::Connection::open(&db).unwrap();
                assert_eq!(connection.execute(
                    "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
                    rusqlite::params![version, STORE_KIT_ID],
                ).unwrap(), 1);
            }
            let root = layer.to_str().unwrap();
            let (mut wire, jobs, serving) = in_process(&state);
            let answer = wire.request("ensure", json!({"projectPath": root}));
            assert_eq!(answer["ok"], true, "rule 11: {answer}");
            assert!(jobs.wait_ended_ok("open", root), "rule 11: {:?}", jobs.all());
            assert!(!jobs.all().iter().any(|line| line.contains("is not an overlay")), "rule 11: {:?}", jobs.all());
            let error = Store::open_reader(&db).err();
            assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "rule 11: {error:?}");
            wire.close();
            serving.join().unwrap();
        }
    };
}
full_index_case!(zit_overlay_folder_holding_a_full_index_drops_it_and_builds_its_layer, None::<i32>);
full_index_case!(zit_overlay_folder_holding_a_version_9_full_index_builds_its_layer, Some(9));
