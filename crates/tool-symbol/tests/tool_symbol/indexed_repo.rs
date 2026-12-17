use graph_data::StoreBatch;
use tool_protocol::ProjectHandle;
use shared_model::{FileRecord, Language, Node};
use std::path::Path;
use project_fake::{node, record, FakeProject};

pub struct IndexedRepo {
    pub project: FakeProject,
}

impl IndexedRepo {
    pub fn new(label: &str, files: &[(&str, &str)]) -> Self {
        let root = Path::new("/symbols").join(label);
        let mut seed = FakeProject::new(&root);
        for &(path, text) in files {
            seed.sources.insert(root.join(path), text, 1000);
        }
        let (files, nodes) = rows(&seed);
        let mut project = FakeProject::with_rows(root, &StoreBatch {
            files: &files, nodes: &nodes, ..Default::default()
        }).unwrap();
        project.sources = std::mem::take(&mut seed.sources);
        Self { project }
    }

    pub fn root(&self) -> &Path { self.project.root() }
}

// The fixtures contain one-line Rust functions, sometimes inside an impl.
pub fn rows(project: &FakeProject) -> (Vec<FileRecord>, Vec<Node>) {
    let mut files = Vec::new();
    let mut nodes = Vec::new();
    let sources = project.sources();
    for file in sources.scan_directory(project.root(), &Default::default()) {
        if !file.ends_with(".rs") { continue; }
        let bytes = sources.read_unbounded_source(&project.root().join(&file)).unwrap();
        let text = String::from_utf8_lossy(&bytes);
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
