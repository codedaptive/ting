//! A single-threaded index with the search sidecar and project table used by Explore.

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::search_writer::SearchWriter;
use ::server_core_anchor::anchor::RepoAnchor;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::server_core_tools::protocol::ToolCall;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use server_core_tools::protocol::Tool;
use std::path::Path;
use std::sync::Arc;
use tool_explore::handlers::explore::{explore_definition, handle_explore};
use tool_explore::registry::explore_tool::ExploreTool;
use tool_support::registry::project_tool::ProjectTool;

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

    /// The repository root.
    pub fn root(&self) -> &Path {
        &self.dir.path
    }

    /// The project opened on its own, for reading what a tool's answer should hold.
    pub fn project(&self) -> IndexedProject {
        IndexedProject::open(self.root()).unwrap()
    }

    /// Exercise the same Explore tool as the registry, anchored at the indexed repository.
    pub fn explore(&self, args: Value) -> String {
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
        let tool = ExploreTool {
            project: ProjectTool {
                name: "explore",
                definition: explore_definition,
                answer: handle_explore,
                worktree_notice: true,
            },
        };
        let result = tool.call(&call).unwrap();
        assert_eq!(result.content.len(), 1);
        assert!(!result.is_error, "{}", result.content[0].text);
        result.content[0].text.clone()
    }
}
