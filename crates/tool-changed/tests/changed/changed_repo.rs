use shared::test_support::TempDir;
use std::path::Path;
use project_fake::FakeProject;
use tool_protocol::{FreshSync, ToolResult};

pub struct IndexedRepo {
    dir: TempDir,
    pub project: FakeProject,
}

impl IndexedRepo {
    pub fn new(label: &str, files: &[(&str, &str)]) -> Self {
        let dir = TempDir::new(label);
        let mut project = FakeProject::with_rows(&dir.path, &Default::default()).unwrap();
        for &(path, text) in files {
            let full = dir.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(&full, text).unwrap();
            project.sources.insert(full, text, 1000);
        }
        Self { dir, project }
    }

    pub fn root(&self) -> &Path { &self.dir.path }

    pub fn call(&self, args: serde_json::Value, sync: Option<&dyn FreshSync>) -> ToolResult {
        tool_changed::handlers::xiu_changed::answer_changed(&self.project, args.as_object().unwrap(), sync)
    }
}
