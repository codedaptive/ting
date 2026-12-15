//! MCP callers answers from a cut-short index while the builder reports a build.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};
use ::cli::registry::tool_registry;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::search_writer::SearchWriter;
use server_core_projects::DiskRoots;
use ::project_roots::resolve_repo_anchor;
use ::server_core_projects::projects::OpenProjects;
use builder_protocol::EnsureOutcome;
use ::server_builder_api::ProjectBuilder;
use ::server_host_session::engine::Engine;
use ::server_host_session::protocol::Session;
use ::store::location::database_path;
use ::store::{IndexCompletion, Store};
use ::tool_support_project::open_indexed_project;

use crate::fixture::{init_repo, TempDir};
use crate::Client;

struct BuildingBuilder(PathBuf);

impl ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync> for BuildingBuilder {
    fn ensure(&self, _project_path: &Path, _anchor_root: &Path) -> EnsureOutcome {
        EnsureOutcome::Building { root: self.0.to_string_lossy().into_owned() }
    }

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, _folder: Option<&str>) -> EnsureOutcome {
        self.ensure(project_path, anchor_root)
    }

    fn release(&self, _root: &Path) {}

    fn stop(&self) {}
}

pub(crate) fn zit_mcp_callers_on_a_cut_short_index_answers_its_state_not_the_building_note() {
    let tmp = TempDir::new("cut-short-callers");
    let dir = tmp.path.join("repo");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/lib.rs"),
        "pub fn target() {}\npub fn caller() { target(); }\n",
    ).unwrap();
    let repo = init_repo(&dir);
    let db = database_path(&repo);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let result = index_repo(&repo, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    store.begin_index_job(1000).unwrap();
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete);
    drop(sidecar);
    store.close().unwrap();

    let projects = OpenProjects::new(Arc::new(open_indexed_project), None);
    let engine = Engine::new(tool_registry(), projects).with_builder(Arc::new(BuildingBuilder(repo.clone())));
    let session = Session::shared(Some(resolve_repo_anchor(&DiskRoots, &repo)), &[], Arc::new(engine));
    let mut client = Client::start(session);
    let reply = client.request(1, "tools/call", json!({
        "name": "callers",
        "arguments": {"projectPath": repo, "symbol": "target", "format": "text"}
    }));
    client.close();
    assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!text.contains("Ting is building the index"), "{text}");
    assert!(text.lines().any(|line| line.starts_with("Index: ")), "{text}");
    assert!(text.contains("last build or sync did not finish"), "{text}");
    assert!(!text.contains("No callers found"), "{text}");
    assert!(text.lines().any(|line| line == "- caller (function) - src/lib.rs:2"), "{text}");
}
