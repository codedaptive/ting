use project_fake::{record, FakeProject};
use tool_protocol::ProjectHandle;
use graph_data::StoreBatch;
use std::path::Path;
use project_fake::session::RecordingSync;

use ::tool_protocol::ToolResult;
use tool_protocol::FreshSyncError;
use serde_json::Value;

pub struct Repo {
    pub project: FakeProject,
}

impl Repo {
    pub fn new() -> Self {
        let root = Path::new("/xiu-c");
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
        }
        let mut project = FakeProject::with_rows(root, &StoreBatch {
            files: &files, ..Default::default()
        }).unwrap();
        for (path, text) in sources {
            project.sources.insert(root.join(path), text, 1000);
        }
        Self { project }
    }
}

pub fn syncing(project: &FakeProject) -> RecordingSync<impl Fn(&Path) -> Result<usize, FreshSyncError> + '_> {
    RecordingSync::new(move |root| {
        assert_eq!(root, project.root());
        let old = project.graph().all_files().unwrap();
        let mut files = vec![];
        let mut changed = 0;
        for row in old {
            if let Ok(bytes) = project.sources().read_unbounded_source(&root.join(&row.path)) {
                let text = String::from_utf8_lossy(&bytes);
                let new = record(&row.path, row.language, &text, row.node_count);
                changed += usize::from(new != row);
                files.push(new);
            } else {
                changed += 1;
            }
        }
        if changed != 0 {
            assert!(project.finish(&StoreBatch { files: &files, ..Default::default() }));
        }
        Ok(changed)
    })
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
