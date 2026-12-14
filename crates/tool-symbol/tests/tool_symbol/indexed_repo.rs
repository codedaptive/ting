use graph_api::StoreBatch;
use shared::test_support::TempDir;
use shared_model::{FileRecord, Language, Node};
use std::path::Path;
use project_fake::{node, record, FakeProject};

pub struct IndexedRepo {
    pub dir: TempDir,
    pub project: FakeProject,
}

impl IndexedRepo {
    pub fn new(label: &str, files: &[(&str, &str)]) -> Self {
        let dir = TempDir::new(label);
        for (path, text) in files {
            let full = dir.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let (files, nodes) = rows(&dir.path);
        let mut project = FakeProject::with_rows(&dir.path, &StoreBatch {
            files: &files, nodes: &nodes, ..Default::default()
        }).unwrap();
        for row in files {
            let path = dir.join(&row.path);
            project.sources.insert(&path, std::fs::read(&path).unwrap(), 1000);
        }
        Self { dir, project }
    }

    pub fn root(&self) -> &Path { &self.dir.path }
}

// The fixtures contain one-line Rust functions, sometimes inside an impl.
pub fn rows(root: &Path) -> (Vec<FileRecord>, Vec<Node>) {
    let mut files = Vec::new();
    let mut nodes = Vec::new();
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") { continue; }
        let file = format!("src/{}", path.file_name().unwrap().to_string_lossy());
        let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        let mut owner = None;
        let start = nodes.len();
        for (i, line) in text.lines().enumerate() {
            if let Some(rest) = line.strip_prefix("impl ") { owner = rest.split_whitespace().next(); }
            let Some((prefix, rest)) = line.split_once("fn ") else { continue; };
            let name = rest.split_once('(').unwrap().0;
            let kind = if owner.is_some() { "method" } else { "function" };
            let mut n = node(&format!("{file}:{name}"), name, kind, "rust", &file, i as u32 + 1);
            n.qualified_name = owner.map_or_else(|| name.to_owned(), |q| format!("{q}::{name}"));
            n.start_column = prefix.encode_utf16().count() as u32;
            n.end_column = line.encode_utf16().count() as u32;
            nodes.push(n);
        }
        files.push(record(&file, Language::Rust, &text, (nodes.len() - start) as u32));
    }
    (files, nodes)
}
