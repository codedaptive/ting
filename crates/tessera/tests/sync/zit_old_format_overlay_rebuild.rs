// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use ::store::{location::database_path, schema::STORE_KIT_ID, LayeredStore, Store, StoreError};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_old_format_overlay_rebuilds_only_its_layer() {
    let tree = temp_tree("old-format-overlay");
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
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let db = database_path(&layer);
    drop(LayeredStore::create(&db, Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
    let connection = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(connection.execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![10, STORE_KIT_ID],
    ).unwrap(), 1);
    drop(connection);
    let root = layer.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&state);
    let answer = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(answer["result"]["kind"], "building", "spec 318-320: {answer}");
    assert!(jobs.wait_ended_ok("open", root), "spec 318-320: {:?}", jobs.all());
    assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))), "spec 318-320: {:?}", jobs.all());
    let error = Store::open_reader(&db).err();
    assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "spec 318-320: {error:?}");
    wire.close();
    serving.join().unwrap();
}
