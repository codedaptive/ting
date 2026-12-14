//! Fixtures for the session's builder gate, using schema-bearing empty indexes and stand-in handles, never a real build.

use server_core_projects::DiskRoots;
use ::project_roots::resolve_repo_anchor;
use project_fake::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::tool_protocol::Tool;
use ::tool_protocol::ToolCall;
use ::server_core_tools::protocol::ToolRegistry;
use ::tool_protocol::ToolResult;
use serde_json::{json, Value};
use server_host_builder::builder::test_builder::RecordingBuilder;
use server_host_builder::builder::ProjectBuilder;
use server_host_builder::builder::ProjectEnsureOutcome;
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::fixture::{ensures, HANDLER_TEXT};

pub(super) struct ProbeTool {
    pub(super) calls: Arc<AtomicUsize>,
    pub(super) open_root: Option<PathBuf>,
    pub(super) recording: Option<Arc<RecordingBuilder>>,
    pub(super) seen_ensures: Arc<Mutex<Vec<usize>>>,
}

impl Tool for ProbeTool {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(builder) = &self.recording {
            self.seen_ensures.lock().unwrap().push(ensures(builder).len());
        }
        if let Some(root) = &self.open_root {
            drop(call.projects.open(root)?);
        }
        Ok(ToolResult::text(HANDLER_TEXT))
    }
}

pub(super) struct Harness {
    pub(super) builder: Arc<RecordingBuilder>,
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
        registry.register(Box::new(ProbeTool {
            calls: calls.clone(),
            open_root: open_root.map(Path::to_path_buf),
            recording: Some(builder.clone()),
            seen_ensures: seen_ensures.clone(),
        }));
        tool_protocol::contracts::tool(registry.get("explore").unwrap());
        let releasing = builder.clone();
        let projects = OpenProjects::new(open_fake_project(), None)
            .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| releasing.release(root)));
        let engine = Arc::new(Engine::new(registry, projects).with_builder(builder.clone()));
        let session = Session::shared(Some(resolve_repo_anchor(&DiskRoots, anchor)), &[], engine.clone());
        Self { builder, engine, calls, seen_ensures, session }
    }

    pub(super) fn outcome(&self, outcome: ProjectEnsureOutcome) {
        *self.builder.outcome.lock().unwrap() = outcome;
    }

    pub(super) fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(super) fn another_session(&self, anchor: &Path) -> Session {
        Session::shared(Some(resolve_repo_anchor(&DiskRoots, anchor)), &[], self.engine.clone())
    }
}
