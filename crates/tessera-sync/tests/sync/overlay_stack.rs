//! A stacked overlay records each worktree's revision and follows a moving middle layer.

use ::builder_registry::{register_project_over, RegisterOptions};
use index_data::ProjectKind;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ccvcslib::{GitVcs, Revision};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{database_path};
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use ::graph_api::SyncReads;
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

fn files(store: &Store) -> Vec<(String, String, ::shared_model::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter()
        .map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_request_layer_over_a_zone_layer_holds_only_the_request_changes", move || {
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
            let reply = wire.request("ensure", json!({"projectPath": root.to_str().unwrap()}));
            assert_eq!(reply["result"]["kind"], "ready", "{reply}");
            let reply = wire.request("caughtUp", json!({"root": root.to_str().unwrap()}));
            assert_eq!(reply["ok"], true, "{reply}");
        }
        let base_reader = || Box::new(Store::open_reader(&database_path(&integration)).unwrap());
        let zone_reader = || LayeredStore::open_reader(&database_path(&zone), base_reader()).unwrap();
        let zone_claim = zone_reader().metadata(INDEXED_AT_COMMIT_KEY).unwrap();
        assert_eq!(zone_claim.as_deref(), Some(zone_head.as_str()));
        let changes = ::index_overlay::overlay_changes(&vcs, &request, &Revision(zone_claim.unwrap()),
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
        assert!(matches!(request_reader().metadata(INDEXED_AT_COMMIT_KEY), Err(::graph_data::GraphError::StaleLayer { .. })));
        let reply = wire.request("ensure", json!({"projectPath": request.to_str().unwrap()}));
        assert_eq!(reply["result"]["kind"], "ready", "{reply}");
        let reply = wire.request("sync", json!({"root": request.to_str().unwrap()}));
        assert!(reply["result"]["filesChanged"].is_number(), "{reply}");
        assert_eq!(zone_reader().metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(zone_head_2.as_str()));
        let layer = request_reader().into_store();
        assert_eq!(files(&layer), files(&full));
        assert_eq!(layer.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(request_head.as_str()));
        wire.close();
        serving.join().unwrap();
    });
}
