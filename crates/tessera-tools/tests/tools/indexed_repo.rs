//! `IndexedRepo`: a small repository indexed by sync's `index_repo` (with a search sidecar) and the server's
//! open-project table over it, for the tools' end-to-end tests through `Tool::call`. A test that only reads its
//! repository takes the one indexed once per test process (`IndexedRepo::shared`).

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
use ::store::location::database_path;
use ::store::Store;
use super::{index_repo, IndexOptions, SearchWriter, tool_registry};
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::IndexedProject;

/// A repository root, indexed, and the server's table over it. Dropping it removes the folder.
pub struct IndexedRepo {
    pub dir: TempDir,
    pub projects: Arc<OpenProjects>,
}

impl IndexedRepo {
    /// Write `files` (path, text) under a fresh root, index it with one thread, and open the server's table.
    pub fn new(label: &str, files: &[(&str, &str)]) -> IndexedRepo {
        let dir = TempDir::new(&format!("tool-{label}"));
        for (path, text) in files {
            let full = dir.path.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions {
            threads: 1,
            ..IndexOptions::default()
        };
        let result =
            index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
        assert!(result.success);
        store.close().unwrap();
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let projects = Arc::new(OpenProjects::new(opener, None));
        IndexedRepo { dir, projects }
    }

    /// The repository named `name`, indexed from `files` on the first call in this test process and returned to every
    /// later call with that name, so a group of tests over the same files indexes them once. Each name always comes
    /// with the same files: later calls' `files` are not read. Only for tests that never write its files or its store
    /// and never assert on its open-project table, which collects the state of every test that shares it. It is never
    /// dropped, so its folder stays in the system temp folder after the process ends.
    pub fn shared(name: &'static str, files: &[(&str, &str)]) -> &'static IndexedRepo {
        static SHARED: Mutex<BTreeMap<&'static str, &'static OnceLock<IndexedRepo>>> =
            Mutex::new(BTreeMap::new());
        // The map lock is held only to find the slot, so groups index their repositories at the same time.
        let slot: &'static OnceLock<IndexedRepo> = SHARED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(name)
            .or_insert_with(|| Box::leak(Box::new(OnceLock::new())));
        slot.get_or_init(|| IndexedRepo::new(name, files))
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
