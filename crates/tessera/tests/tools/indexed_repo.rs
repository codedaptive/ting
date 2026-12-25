use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use serde_json::Value;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::test_support::TempDir;
use ::store::location::{database_path, search_index_file_path};
use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::IndexedProject;
use ::cli::registry::tool_registry;
use ::search::search::corpus::SearchWriter;

#[allow(dead_code)]
#[path = "fixture_slot.rs"]
pub(crate) mod fixture_slot;

use self::fixture_slot::{fixture_slot, FixtureSlot};

pub struct IndexedRepo {
    pub dir: Arc<TempDir>,
    pub projects: Arc<OpenProjects>,
    _slot: Option<FixtureSlot<'static>>,
}

struct ThreadRepos {
    repos: Vec<(&'static str, &'static IndexedRepo)>,
    slot: Option<FixtureSlot<'static>>,
}

impl Drop for ThreadRepos {
    fn drop(&mut self) {
        for (_, repo) in &self.repos {
            repo.projects.close_all();
        }
    }
}

thread_local! {
    static THREAD_REPOS: RefCell<ThreadRepos> = const {
        RefCell::new(ThreadRepos { repos: Vec::new(), slot: None })
    };
}

impl IndexedRepo {
    pub fn new(label: &str, files: &[(&str, &str)]) -> IndexedRepo {
        let slot = fixture_slot();
        let dir = Self::build(label, files);
        IndexedRepo {
            dir: Arc::new(dir),
            projects: open_projects(),
            _slot: Some(slot),
        }
    }

    fn build(label: &str, files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new(&format!("tool-{label}"));
        for (path, text) in files {
            let full = dir.path.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&search_index_file_path(&db)).unwrap();
        let options = IndexOptions {
            threads: 1,
            ..IndexOptions::default()
        };
        let result =
            index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
        assert!(result.success);
        store.close().unwrap();
        dir
    }

    pub fn shared(name: &'static str, files: &[(&str, &str)]) -> &'static IndexedRepo {
        THREAD_REPOS.with(|held| {
            let mut held = held.borrow_mut();
            if let Some((_, repo)) = held.repos.iter().find(|(held_name, _)| *held_name == name) {
                return *repo;
            }
            if held.slot.is_none() {
                held.slot = Some(fixture_slot());
            }
            let repo: &'static IndexedRepo = Box::leak(Box::new(IndexedRepo {
                dir: shared_dir(name, files),
                projects: open_projects(),
                _slot: None,
            }));
            held.repos.push((name, repo));
            repo
        })
    }

    /// The repository root.
    pub fn root(&self) -> &Path {
        &self.dir.path
    }

    /// The project opened on its own, for reading what a tool's answer should hold.
    pub fn project(&self) -> IndexedProject {
        IndexedProject::open(self.root()).unwrap()
    }

    /// Call `tool` with `args` as the server does, from a session anchored at the root.
    pub fn call(&self, tool: &str, args: Value) -> ToolResult {
        let Value::Object(args) = args else {
            panic!("not an object")
        };
        let call = ToolCall {
            project_path: self.root().to_path_buf(),
            focus: Vec::new(),
            args,
            anchor: RepoAnchor {
                launch_dir: self.root().to_path_buf(),
                root: self.root().to_path_buf(),
                common_dir: None,
            },
            projects: self.projects.clone(),
        };
        let result = tool_registry().get(tool).unwrap().call(&call).unwrap();
        assert_eq!(result.content.len(), 1);
        result
    }

    /// The text of a successful answer.
    pub fn text(&self, tool: &str, args: Value) -> String {
        let result = self.call(tool, args);
        assert!(!result.is_error, "{}", result.content[0].text);
        result.content[0].text.clone()
    }
}

fn open_projects() -> Arc<OpenProjects> {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(OpenProjects::new(opener, None))
}

fn shared_dir(name: &'static str, files: &[(&str, &str)]) -> Arc<TempDir> {
    static SHARED: Mutex<BTreeMap<&'static str, &'static OnceLock<Arc<TempDir>>>> =
        Mutex::new(BTreeMap::new());
    let built: &'static OnceLock<Arc<TempDir>> = SHARED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(name)
        .or_insert_with(|| Box::leak(Box::new(OnceLock::new())));
    built
        .get_or_init(|| Arc::new(IndexedRepo::build(name, files)))
        .clone()
}
