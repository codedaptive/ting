//! The state one server shares between its sessions.

use tool_protocol::Projects;
use builder_protocol::{EnsureOutcome, UnbuiltDirectory};
use server_builder_api::ProjectBuilder;
use ::server_core_wire::protocol::building_note::building_note;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use crate::maintenance::{wall_clock_ms, LastCall};
use ::server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use std::sync::{Arc, Mutex};

/// The heavyweight, shared part of a server (the fork's `MCPEngine`): the tool registry, the open-project
/// table, the latest client activity, and the index builder when it has one. The machine server makes one and
/// every connection's session serves from it; the proxy's handshake session has one of its own that opens
/// nothing. A session keeps only what is its client's: its anchor, focus, allowlist and opaque tool state.
pub struct Engine {
    pub(crate) savings: Option<Arc<SavingsFactory>>,
    pub registry: Arc<ToolRegistry>,
    pub projects: Arc<OpenProjects>,
    /// Shared client activity for the machine server's maintenance quiet deadline.
    pub last_call: Arc<LastCall>,
    /// Asked to `ensure` when a call's index is not already open and held, or may need a seed or rebuild.
    /// None: no builder, every call is answered from whatever index exists.
    pub builder: Option<Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>>,
    /// Shared across sessions; the protocol bounds each map before inserting a new lifecycle note.
    pub(crate) builder_guidance: Mutex<BuilderGuidance>,
}

impl Engine {
    /// An engine serving the tools in `registry` with the open-project table `projects`, and no builder
    /// (`with_builder` gives it one).
    pub fn new(registry: impl Into<Arc<ToolRegistry>>, projects: OpenProjects) -> Engine {
        Engine {
            savings: None,
            registry: registry.into(),
            projects: Arc::new(projects),
            last_call: Arc::new(LastCall::new(wall_clock_ms())),
            builder: None,
            builder_guidance: Mutex::new(Default::default()),
        }
    }

    /// Give each connection a fresh account using its own key and display preference.
    pub fn with_savings(mut self, factory: impl Fn(Option<&str>, bool) -> Box<dyn tool_protocol::SavingsSession> + Send + Sync + 'static) -> Self {
        self.savings = Some(Arc::new(factory));
        self
    }

    /// This engine, asking `builder` to `ensure` when the call's index is not already open and held, or may
    /// need a seed or rebuild. Releasing roots and catching a stale layer up before each open of a root the table
    /// does not hold are the table's hooks (`OpenProjects::with_release_hook_in`, `with_open_hook`);
    /// stopping is left to whoever made the engine, after it has shut down.
    pub fn with_builder(self, builder: Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>) -> Engine {
        Engine { builder: Some(builder), ..self }
    }

    /// Lets go of every open project and ends every status change-count measurement, waiting for both.
    /// They run together so shutdown also releases measurement workers that can hold the index or project
    /// directory. This does not stop the builder; its owner is responsible for stopping it. Both operations
    /// tolerate repeat calls.
    pub fn stop(&self) {
        std::thread::scope(|scope| {
            scope.spawn(::repo_state_freshness::end_freshness_measurements);
            self.projects.close_all();
        });
    }
}

/// Both maps share one lock so replacing one kind of guidance also removes the other atomically.
/// Each map is bounded independently by the protocol's `insert_bounded` when an outcome is recorded.
#[derive(Default)]
pub(crate) struct BuilderGuidance {
    pub(crate) unseeded_worktrees: HashMap<PathBuf, PathBuf>,
    pub(crate) unbuilt_directories: HashMap<PathBuf, UnbuiltDirectory>,
}

impl Engine {
    /// Opens `root` for the pinned opener, with no session: the builder
    /// takes its hold first (`ensure`, with `root` as its own anchor), then the table opens the row. Err when there
    /// is no builder, with the building note when the builder answers that it is building, or with
    /// the table's message when it cannot open (as when the server is shutting down). If the open fails, no table
    /// row exists to release the hold later, so it is released at once.
    pub fn open_pinned(&self, root: &Path) -> Result<(), String> {
        let builder = self.builder.as_deref().ok_or_else(|| "The server has no index builder.".to_string())?;
        if let EnsureOutcome::Building { root: building } = builder.ensure(root, root) {
            return Err(building_note(Path::new(&building)));
        }
        if let Err(err) = self.projects.open(root) {
            builder.release(root);
            return Err(err);
        }
        Ok(())
    }

    /// True when the table holds `root` (any spelling: it is keyed by its canonical root) AND the builder reports
    /// a hold on it (`freshness` is Some). Open alone is not enough: a root opened after `ensure` answered none
    /// is open but neither watched nor synced, so the pinned opener asks the builder again. Without a builder
    /// nothing is held, so this is false.
    pub fn is_pinned_open(&self, root: &Path) -> bool {
        let canonical = self.projects.root_probe().canonical(root);
        self.projects.roots().contains(&canonical)
            && self.builder.as_ref().is_some_and(|builder| builder.freshness(root).is_some())
    }
}

type SavingsFactory = dyn Fn(Option<&str>, bool) -> Box<dyn tool_protocol::SavingsSession> + Send + Sync;
