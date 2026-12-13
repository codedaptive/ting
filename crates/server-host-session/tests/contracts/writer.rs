use tool_protocol::Projects;
use ::builder::{InitAnswer, SeedOutcome};
use index_data::{IndexResult, SyncResult};
use project_fake::open_fake_project;
use server_core::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Default)]
pub(super) struct FakeBuilder {
    pub(super) answer: Option<Result<Option<SyncResult>, WatchSyncError>>,
    pub(super) seed_answer: Option<SeedOutcome>,
    pub(super) roots: Mutex<Vec<PathBuf>>,
    /// Each `sync_in` or `seed_in` asked: (method, root, folder key).
    pub(super) asked_in: Mutex<Vec<(&'static str, PathBuf, Option<String>)>>,
    /// What `init`, `index` and `remove_index` fail with; None: each answers what `FakeBuilder`'s methods give.
    pub(super) write_error: Option<WatchSyncError>,
    /// Each `init`, `index` or `remove_index` asked: (method, root, folder, quiet; false for the two without it).
    pub(super) writes: Mutex<Vec<(&'static str, PathBuf, Option<String>, bool)>>,
    /// The engine's table, when set: each write starts an open of its root in the server's own folder on a thread
    /// of its own (`probe`), gives it `PROBE_WINDOW`, and logs in `events` when it answers and when the open did.
    pub(super) projects: OnceLock<Arc<OpenProjects>>,
    pub(super) probe: Mutex<Option<JoinHandle<()>>>,
    pub(super) events: Arc<Mutex<Vec<&'static str>>>,
}

/// How long a probing write lets its open run before it answers. Only an open the server failed to hold back can
/// finish in it; when the server holds it back, the order is the same however long or short this is.
const PROBE_WINDOW: Duration = Duration::from_millis(50);

/// The `extraction` of the sync row below, as a build answer on the wire.
pub(super) fn build_json() -> Value {
    json!({
        "success": true, "cancelled": false, "filesDiscovered": 1, "filesIndexed": 1, "filesUnsupported": 0,
        "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 2, "edgesCreated": 1, "referencesStored": 0,
        "errors": [], "resolutionError": null, "totalMs": 1.5, "warnings": []
    })
}

impl FakeBuilder {
    fn write<T>(
        &self,
        method: &'static str,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        ok: T,
    ) -> Option<Result<T, WatchSyncError>> {
        self.writes.lock().unwrap().push((method, root.to_owned(), folder.map(str::to_string), quiet));
        if let Some(projects) = self.projects.get().cloned() {
            let (root, events) = (root.to_owned(), self.events.clone());
            *self.probe.lock().unwrap() = Some(std::thread::spawn(move || {
                drop(projects.open_in(&root, None).unwrap());
                events.lock().unwrap().push("opened");
            }));
            std::thread::sleep(PROBE_WINDOW);
            self.events.lock().unwrap().push("builder answered");
        }
        Some(self.write_error.clone().map_or(Ok(ok), Err))
    }
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn sync(&self, root: &Path) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_owned());
        self.answer.clone()
    }
    fn seed(&self, project_path: &Path) -> Option<SeedOutcome> {
        self.roots.lock().unwrap().push(project_path.to_owned());
        self.seed_answer.clone()
    }
    fn sync_in(&self, root: &Path, folder: Option<&str>) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        self.asked_in.lock().unwrap().push(("sync_in", root.to_owned(), folder.map(str::to_string)));
        self.sync(root)
    }
    fn seed_in(&self, project_path: &Path, folder: Option<&str>) -> Option<SeedOutcome> {
        self.asked_in.lock().unwrap().push(("seed_in", project_path.to_owned(), folder.map(str::to_string)));
        self.seed(project_path)
    }
    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, WatchSyncError>> {
        self.write("init", root, folder, false, InitAnswer::AlreadyInitialized { root: "/r".into() })
    }
    fn index(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
    ) -> Option<Result<IndexResult, WatchSyncError>> {
        self.write("index", root, folder, quiet, serde_json::from_value(build_json()).unwrap())
    }
    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<bool, WatchSyncError>> {
        self.write("remove_index", root, folder, false, true)
    }
}

pub(super) fn session(builder: Option<Arc<FakeBuilder>>) -> Session {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let engine = match builder {
        Some(builder) => engine.with_builder(builder),
        None => engine,
    };
    Session::shared(None, &[], Arc::new(engine)).with_control_client(true)
}

pub(super) fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc":"2.0","id":3,"method":"ccting/indexWrite","params":params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}
