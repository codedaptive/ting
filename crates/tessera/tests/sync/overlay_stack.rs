// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{GitVcs, Revision};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{LayeredStore, Store, SyncReads};
use serde_json::json;

use crate::builder_service_support::{in_process, Wire};
use crate::builder_process_support::wait_for;
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_service_thread::TestServiceThread;

fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter()
        .map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn overlay_stack() -> (TempTree, Wire, TestServiceThread, String, String) {
    let tree = temp_tree("overlay-stack");
    let integration = tree.root.join("integration");
    let zone = tree.root.join("zone");
    let request = tree.root.join("request");
    let state = tree.root.join("state");
    for (path, body) in [("edit.rs", "pub fn edit() {}\n"), ("delete.rs", "pub fn delete() {}\n"),
        ("keep.rs", "pub fn keep() {}\n")] {
        write(&integration, path, body);
    }
    git(&integration, &["init", "-q"]);
    write(&integration, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&integration, &["add", "."]);
    git(&integration, &["commit", "-q", "-m", "integration"]);
    let vcs = GitVcs::default();
    let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1,
        resolve: false, git: Some(&vcs), ..IndexOptions::default() };
    let base = Store::open_writer(&database_path(&integration)).unwrap();
    assert!(index_repo(&integration, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    base.close().unwrap();

    git(&integration, &["worktree", "add", "-q", "--detach", zone.to_str().unwrap(), "HEAD"]);
    write(&zone, "edit.rs", "pub fn edited() {}\n");
    write(&zone, "add.rs", "pub fn added() {}\n");
    std::fs::remove_file(zone.join("delete.rs")).unwrap();
    git(&zone, &["add", "-A"]);
    git(&zone, &["commit", "-q", "-m", "zone"]);
    let zone_head = git(&zone, &["rev-parse", "HEAD"]);
    register_project_over(&state, &zone, &RegisterOptions {
        base: Some(integration.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..RegisterOptions::default()
    }, &vcs).unwrap();

    git(&zone, &["worktree", "add", "-q", "--detach", request.to_str().unwrap(), "HEAD"]);
    write(&request, "keep.rs", "pub fn request_change() {}\n");
    git(&request, &["add", "-A"]);
    git(&request, &["commit", "-q", "-m", "request"]);
    let request_head = git(&request, &["rev-parse", "HEAD"]);
    register_project_over(&state, &request, &RegisterOptions {
        base: Some(zone.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..RegisterOptions::default()
    }, &vcs).unwrap();

    let (mut wire, _, serving) = in_process(&state);
    for root in [&zone, &request] {
        let cell = std::cell::RefCell::new(&mut wire);
        assert!(wait_for(|| cell.borrow_mut().request("ensure", json!({"projectPath": root.to_str().unwrap()}))["result"]["kind"] == "ready"), "rule 10: {} did not become ready", root.display());
        let reply = wire.request("caughtUp", json!({"root": root.to_str().unwrap()}));
        assert_eq!(reply["ok"], true, "{reply}");
    }
    (tree, wire, serving, zone_head, request_head)
}

#[test]
fn zit_request_layer_over_a_zone_layer_holds_only_the_request_changes() {
    let (tree, mut wire, serving, zone_head, request_head) = overlay_stack();
    let integration = tree.root.join("integration");
    let zone = tree.root.join("zone");
    let request = tree.root.join("request");
    let vcs = GitVcs::default();
    let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1,
        resolve: false, git: Some(&vcs), ..IndexOptions::default() };
    let base_reader = || Box::new(Store::open_reader(&database_path(&integration)).unwrap());
    let zone_reader = || LayeredStore::open_reader(&database_path(&zone), base_reader()).unwrap();
    let zone_claim = zone_reader().metadata(INDEXED_AT_COMMIT_KEY).unwrap();
    assert_eq!(zone_claim.as_deref(), Some(zone_head.as_str()));
    let changes = ::index::overlay::overlay_changes(&vcs, &request, &Revision(zone_claim.unwrap()),
        &|p| request.join(p).symlink_metadata().is_ok()).unwrap();
    assert_eq!(changes.changed, ["keep.rs"]);
    assert!(changes.removed.is_empty());
    let request_reader = || LayeredStore::open_reader(&database_path(&request), Box::new(zone_reader())).unwrap();
    let layer = request_reader().into_store();
    assert_eq!(layer.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(request_head.as_str()));
    let full = Store::open_writer(&tree.root.join("full.db")).unwrap();
    assert!(index_repo(&request, &full, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(files(&layer), files(&full));
    drop(layer);

    write(&zone, "add.rs", "pub fn zone_moved() {}\n");
    git(&zone, &["add", "-A"]);
    git(&zone, &["commit", "-q", "-m", "zone moves"]);
    let zone_head_2 = git(&zone, &["rev-parse", "HEAD"]);
    let reply = wire.request("sync", json!({"root": zone.to_str().unwrap()}));
    assert!(reply["result"]["filesChanged"].is_number(), "{reply}");
    match request_reader().metadata(INDEXED_AT_COMMIT_KEY) {
        Err(::store::StoreError::StaleLayer { .. }) => {}
        Ok(claim) => assert_eq!(claim.as_deref(), Some(request_head.as_str())),
        Err(error) => panic!("{error:?}"),
    }
    let cell = std::cell::RefCell::new(&mut wire);
    assert!(wait_for(|| cell.borrow_mut().request("ensure", json!({"projectPath": request.to_str().unwrap()}))["result"]["kind"] == "ready"), "rule 78: the request did not become ready after the zone moved");
    let reply = wire.request("sync", json!({"root": request.to_str().unwrap()}));
    assert!(reply["result"]["filesChanged"].is_number(), "{reply}");
    assert_eq!(zone_reader().metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(zone_head_2.as_str()));
    let layer = request_reader().into_store();
    assert_eq!(files(&layer), files(&full));
    assert_eq!(layer.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(request_head.as_str()));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_request_layer_over_a_commit_only_zone_move_records_the_commit_in_one_write() {
    let (tree, mut wire, serving, _, request_head) = overlay_stack();
    let integration = tree.root.join("integration");
    let zone = tree.root.join("zone");
    let request = tree.root.join("request");
    let base_reader = || Box::new(Store::open_reader(&database_path(&integration)).unwrap());
    let zone_reader = || LayeredStore::open_reader(&database_path(&zone), base_reader()).unwrap();
    let request_reader = || LayeredStore::open_reader(&database_path(&request), Box::new(zone_reader())).unwrap();
    let before = request_reader().write_count().unwrap();

    git(&zone, &["commit", "-q", "--allow-empty", "-m", "zone commit only"]);
    let zone_head_3 = git(&zone, &["rev-parse", "HEAD"]);
    let reply = wire.request("sync", json!({"root": zone.to_str().unwrap()}));
    assert!(reply["result"]["filesChanged"].is_number(), "{reply}");
    assert_eq!(zone_reader().metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(zone_head_3.as_str()));

    let cell = std::cell::RefCell::new(&mut wire);
    assert!(wait_for(|| cell.borrow_mut().request("ensure", json!({"projectPath": request.to_str().unwrap()}))["result"]["kind"] == "ready"));
    let reply = wire.request("sync", json!({"root": request.to_str().unwrap()}));
    assert!(reply["result"]["filesChanged"].is_number(), "{reply}");

    let layer = request_reader();
    assert_eq!(layer.write_count().unwrap(), before);
    assert_eq!(layer.own_completion().unwrap(), ::store::IndexCompletion::Complete);
    assert_eq!(layer.own_metadata(::store::schema::INDEX_INCOMPLETE_KEY).unwrap(), None);
    assert_eq!(layer.own_metadata("layer_base_commit").unwrap().as_deref(), Some(zone_head_3.as_str()));
    let claim = ::index::overlay::base_claim(&zone_reader()).unwrap();
    assert_eq!(::index::overlay::layer_currency_over(&layer, &claim).unwrap(), ::index::overlay::OverlayCurrency::Current);
    assert_eq!(layer.own_metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(request_head.as_str()));
    wire.close();
    serving.join().unwrap();
}
