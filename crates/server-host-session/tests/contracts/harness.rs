//! Fixtures for the session's builder gate, using in-memory indexes and stand-in handles, never a real build.

use server_core_projects::DiskRoots;
use ::project_roots::resolve_repo_anchor;
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use server_builder_fake::RecordingBuilder;
use server_builder_api::ProjectBuilder;
use builder_protocol::EnsureOutcome;
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::fixture::{ensures, HANDLER_TEXT};

pub(super) struct Harness {
    pub(super) builder: Arc<RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>,
    pub(super) engine: Arc<Engine>,
    pub(super) calls: Arc<AtomicUsize>,
    pub(super) seen_ensures: Arc<Mutex<Vec<usize>>>,
    pub(super) session: Session,
}

impl Harness {
    pub(super) fn new(anchor: &Path, open_root: Option<&Path>) -> Self {
        let builder = Arc::new(RecordingBuilder::default());
        let calls = Arc::new(AtomicUsize::new(0));
        let seen_ensures = Arc::new(Mutex::new(Vec::new()));
        let mut registry = ToolRegistry::new();
        let held = builder.clone();
        let observations = seen_ensures.clone();
        registry.register(Box::new(server_tool_fake::ProbeTool {
            calls: calls.clone(),
            open_root: open_root.map(Path::to_path_buf),
            before_open: Box::new(move || observations.lock().unwrap().push(ensures(&held).len())),
            text: HANDLER_TEXT,
        }));
        tool_protocol::contracts::tool(registry.get("explore").unwrap());
        let releasing = builder.clone();
        let projects = OpenProjects::new(open_fake_project(), None)
            .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| releasing.release(root)));
        let projects = if let Some(root) = open_root {
            let mut roots = super::fixture::roots(&[(root, None)]);
            roots.checkouts.insert(root.into(), Some(root.join(".git")));
            projects.with_root_probe(Arc::new(roots))
        } else {
            projects
        };
        let engine = Arc::new(Engine::new(registry, projects).with_builder(builder.clone()));
        let session = Session::shared(Some(resolve_repo_anchor(&DiskRoots, anchor)), &[], engine.clone());
        Self { builder, engine, calls, seen_ensures, session }
    }

    pub(super) fn outcome(&self, outcome: EnsureOutcome) {
        *self.builder.outcome.lock().unwrap() = Some(outcome);
    }

    pub(super) fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(super) fn another_session(&self, anchor: &Path) -> Session {
        Session::shared(Some(resolve_repo_anchor(&DiskRoots, anchor)), &[], self.engine.clone())
    }
}
