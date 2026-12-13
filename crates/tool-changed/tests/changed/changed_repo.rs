//! A temp root with the given files on disk and an empty index recorded as one finished index job (no rows, write
//! count 1, so it reads complete; project admission only needs an index file it can open), and a call that runs a
//! tool bare or in a session with a lent `FreshSync`.

use std::path::Path;
use std::sync::{Arc, Mutex};

use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::tool_protocol::RepoAnchor;
use ::server_core_projects::projects::{OpenProjects, ProjectOpener};
use ::tool_protocol::{FreshSync, SessionCall, Tool, ToolCall, ToolResult};
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::{Store, StoreBatch};
use ::tool_support::project::open_indexed_project;
use serde_json::Value;

pub struct IndexedRepo {
    dir: TempDir,
    projects: Arc<OpenProjects>,
}

impl IndexedRepo {
    pub fn new(label: &str, files: &[(&str, &str)]) -> Self {
        let dir = TempDir::new(&format!("tool-{label}"));
        for (path, text) in files {
            let full = dir.path.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let writer = Store::open_writer(&database_path(&dir.path)).unwrap();
        writer
            .finish_index_job(&StoreBatch::default(), &[], 1_000)
            .unwrap();
        writer.close().unwrap();
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let projects = Arc::new(OpenProjects::new(opener, None));
        Self { dir, projects }
    }

    pub fn root(&self) -> &Path {
        &self.dir.path
    }

    pub fn call(&self, tool: &dyn Tool, args: Value, sync: Option<&dyn FreshSync>) -> ToolResult {
        let call = ToolCall {
            project_path: self.root().to_path_buf(),
            focus: Vec::new(),
            args: args.as_object().unwrap().clone(),
            anchor: RepoAnchor {
                launch_dir: self.root().to_path_buf(),
                root: self.root().to_path_buf(),
                common_dir: None,
            },
            projects: self.projects.clone(),
        };
        let result = match sync {
            Some(sync) => {
                let slot = Mutex::new(None);
                let allowlist = ToolAllowlist::default();
                let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(sync);
                tool.call_in_session(&call, &session).unwrap()
            }
            None => tool.call(&call).unwrap(),
        };
        assert_eq!(result.content.len(), 1);
        result
    }
}
