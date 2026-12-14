use project_fake::{record, FakeProject};
use tool_protocol::ProjectHandle;
use graph_api::StoreBatch;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::tool_protocol::ToolResult;
use ::tool_protocol::{FreshSync, FreshSyncError};
use ::shared::test_support::TempDir;
use serde_json::Value;

pub struct Repo {
    pub dir: TempDir,
    pub project: FakeProject,
}

impl Repo {
    pub fn new() -> Self {
        let dir = TempDir::new("xiu-c");
        let sources = [
            (
                "Cargo.toml",
                "[package]\nname = \"my-lib\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", "pub mod a;\n"),
            ("src/a.rs", "pub mod b;\n"),
            ("src/a/b.rs", "pub fn b() {}\n"),
            ("src/main.rs", "mod cli;\nfn main() {}\n"),
            ("src/cli.rs", "fn cli() {}\n"),
            ("src/orphan.rs", "fn orphan() {}\n"),
            ("pkg/__init__.py", ""),
            ("pkg/mod.py", "from ..pkg import a, b as c\nimport a.b, c as d\n"),
            ("imports.rs", "use a::{b::C, d::{E, F as G}, self};\nuse regex;\n"),
            ("other.js", "export function f() {}\n"),
        ];
        let mut files = vec![];
        for (path, text) in sources {
            let language = source_model::project_language(path, Some(text), None, |_| false);
            files.push(record(path, language, text, 0));
            let full = dir.path.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let mut project = FakeProject::with_rows(&dir.path, &StoreBatch {
            files: &files, ..Default::default()
        }).unwrap();
        for (path, text) in sources {
            project.sources.insert(dir.join(path), text, 1000);
        }
        Self { dir, project }
    }
}

pub struct SyncingFreshSync<'a>(pub Mutex<Vec<PathBuf>>, pub &'a FakeProject);

impl FreshSync for SyncingFreshSync<'_> {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        assert_eq!(root, self.1.root());
        let old = self.1.graph().all_files().unwrap();
        let mut files = vec![];
        let mut changed = 0;
        for row in old {
            if let Ok(text) = std::fs::read_to_string(root.join(&row.path)) {
                let new = record(&row.path, row.language, &text, row.node_count);
                changed += usize::from(new != row);
                files.push(new);
            } else {
                changed += 1;
            }
        }
        if changed != 0 {
            assert!(self.1.finish(&StoreBatch { files: &files, ..Default::default() }));
        }
        Ok(changed)
    }
}

#[derive(Default)]
pub struct RecordingFreshSync(pub Mutex<Vec<PathBuf>>);

impl FreshSync for RecordingFreshSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        Ok(0)
    }
}

pub fn json_answer(result: ToolResult) -> Value {
    assert!(!result.is_error, "{}", result.content[0].text);
    serde_json::from_str(&result.content[0].text).unwrap()
}

pub fn assert_hash(value: &Value) {
    let hash = value.as_str().unwrap();
    assert_eq!(hash.len(), 64);
    assert!(hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
}
