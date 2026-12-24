// codechi:test zit

#[cfg(test)]
use super::Session;
#[cfg(test)]
use ::server_core::protocol::{Tool, ToolCall, ToolRegistry, ToolResult};
#[cfg(test)]
use ::server_core::anchor::resolve_repo_anchor;
#[cfg(test)]
use crate::builder::test_builder::RecordingBuilder;
#[cfg(test)]
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
#[cfg(test)]
use crate::engine::Engine;
#[cfg(test)]
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::shared::PROGRAM_NAME;
#[cfg(test)]
use ::store::location::database_path;
#[cfg(test)]
use ::builder::BuilderFreshness;
#[cfg(test)]
use serde_json::{json, Value};
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(test)]
use std::sync::{Arc, Mutex};

#[cfg(test)]
pub(super) const HANDLER_TEXT: &str = "the handler ran";

#[cfg(test)]
pub(super) fn none() -> ProjectEnsureOutcome {
    ProjectEnsureOutcome::None {
        worktree: None,
        unbuilt: None,
    }
}

#[cfg(test)]
pub(super) fn marker(root: &Path) {
    finished_index(&database_path(root));
}

#[cfg(test)]
pub(super) fn marker_in(root: &Path, folder: &str) {
    finished_index(&::store::location::database_path_in(root, Some(folder)));
}

#[cfg(test)]
fn finished_index(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let store = ::store::Store::open_writer(path).unwrap();
    store.finish_index_job(&::store::StoreBatch::default(), &[], 0).unwrap();
    store.close().unwrap();
}

#[cfg(test)]
pub(super) fn assert_no_data_dir_env() {
    assert!(
        std::env::var_os("CCTING_DIR").is_none(),
        "run with CCTING_DIR unset: the server's own data folder is read from it"
    );
}

#[cfg(test)]
pub(super) fn fresh(root: &Path) -> BuilderFreshness {
    BuilderFreshness {
        root: root.to_string_lossy().into_owned(),
        watching: true,
        caught_up: true,
        degraded_reason: None,
        recovering: false,
        pending_files: Vec::new(),
    }
}

#[cfg(test)]
pub(super) struct ProbeTool {
    pub(super) calls: Arc<AtomicUsize>,
    pub(super) open_root: Option<PathBuf>,
    pub(super) recording: Option<Arc<RecordingBuilder>>,
    pub(super) seen_ensures: Arc<Mutex<Vec<usize>>>,
}

#[cfg(test)]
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
            self.seen_ensures
                .lock()
                .unwrap()
                .push(ensures(builder).len());
        }
        if let Some(root) = &self.open_root {
            drop(call.projects.open(root)?);
        }
        Ok(ToolResult::text(HANDLER_TEXT))
    }
}

#[cfg(test)]
pub(super) struct Harness {
    pub(super) builder: Arc<RecordingBuilder>,
    pub(super) engine: Arc<Engine>,
    pub(super) calls: Arc<AtomicUsize>,
    pub(super) seen_ensures: Arc<Mutex<Vec<usize>>>,
    pub(super) session: Session,
}

#[cfg(test)]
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
        let releasing = builder.clone();
        let projects = OpenProjects::new(open_fake_project(), None)
            .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| releasing.release(root)));
        let engine = Arc::new(Engine::new(registry, projects).with_builder(builder.clone()));
        let session = Session::shared(Some(resolve_repo_anchor(anchor)), &[], engine.clone());
        Self {
            builder,
            engine,
            calls,
            seen_ensures,
            session,
        }
    }

    pub(super) fn outcome(&self, outcome: ProjectEnsureOutcome) {
        *self.builder.outcome.lock().unwrap() = outcome;
    }

    pub(super) fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(super) fn another_session(&self, anchor: &Path) -> Session {
        Session::shared(Some(resolve_repo_anchor(anchor)), &[], self.engine.clone())
    }
}

#[cfg(test)]
pub(super) fn ensures(builder: &RecordingBuilder) -> Vec<String> {
    builder
        .asked()
        .into_iter()
        .filter(|line| line.starts_with("ensure "))
        .collect()
}

#[cfg(test)]
pub(super) fn call(session: &Session, path: &Path) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": 71, "method": "tools/call",
        "params": {"name": "explore", "arguments": {"projectPath": path}}
    });
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

#[cfg(test)]
pub(super) fn assert_text(reply: Value, expected: &str) {
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    assert_eq!(
        reply["result"],
        json!({"content": [{"type": "text", "text": expected}]})
    );
}

pub fn building_text(root: &Path) -> String {
    format!(
        "Ting is building the index for {}. It is not ready yet; use your built-in tools \
         (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
         repository takes minutes to build.",
        root.display()
    )
}

pub fn worktree_text(path: &Path, worktree: &Path) -> String {
    format!(
        "The project at {} isn't indexed with Ting yet: it is in the git worktree ({}), \
         which has no index of its own, and Ting could not give it one (the copy from another worktree of its \
         repository failed, the build failed, or automatic indexing is off), so Ting cannot query it \
         now. Use your built-in tools (Read/Grep/Glob) for that codebase \
         meanwhile. The next Ting call here tries again where it can: a failed copy is retried on the \
         next call. If it keeps failing, the user can run '{PROGRAM_NAME} init' in a \
         worktree of this repository to index it by hand.",
        path.display(), worktree.display()
    )
}

pub fn unbuilt_text(path: &Path, root: &Path, unsafe_reason: Option<&str>) -> String {
    let why = match unsafe_reason.filter(|reason| !reason.is_empty()) {
        Some(reason) => format!(
            "Ting does not build an index for {} ({reason}), which is too broad or too sensitive to index",
            root.display()
        ),
        None => format!(
            "the build of the index for {} failed, and Ting will not retry it until the Ting server restarts",
            root.display()
        ),
    };
    format!(
        "The directory at {} isn't indexed with Ting, and {why}. \
         Use your built-in tools (Read/Grep/Glob) for code in it. \
         A project inside {} is indexed when you name it: pass a projectPath that is a git repository \
         inside it, or a directory the user has set up with '{PROGRAM_NAME} init'.",
        path.display(), root.display()
    )
}
