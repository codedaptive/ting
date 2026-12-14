//! Small graphs with sources that agree with the index.
use crate::FakeProject;
use shared_model::{Edge, FileRecord, Language, Node, NodeKind};

/// Use the supplied name for both spellings and include three lines after the start.
pub fn symbol(id: &str, kind: NodeKind, name: &str, path: &str, line: u32) -> Node {
    Node {
        id: id.into(), kind, name: name.into(), qualified_name: name.into(), file_path: path.into(),
        language: Language::Rust, start_line: line, end_line: line + 3, start_column: 0, end_column: 0,
        docstring: None, signature: None, visibility: None, is_exported: None, is_async: None, is_static: None,
        is_abstract: None, decorators: None, type_parameters: None, return_type: None, updated_at: 0,
    }
}

/// One empty file per distinct node path, with the number of definitions in that file.
pub fn graph_files(nodes: &[Node]) -> Vec<FileRecord> {
    let mut counts = std::collections::BTreeMap::new();
    for node in nodes {
        *counts.entry(node.file_path.as_str()).or_insert(0) += 1;
    }
    counts.into_iter().map(|(path, count)| source_record(path, "", count)).collect()
}

/// The index row for a source at one second after the epoch.
pub fn source_record(path: &str, text: &str, node_count: u32) -> FileRecord {
    FileRecord {
        content_hash: source_model::hash_content(text), size: text.len() as u64,
        node_count, modified_at: 1000, indexed_at: 1000, generated: Some(false),
        path: path.into(), language: Language::Rust, errors: None,
    }
}

/// Seed a graph with empty, current files for every node path.
pub fn graph_project(label: &str, nodes: &[Node], edges: &[Edge]) -> FakeProject {
    let files = graph_files(nodes);
    let rows = graph_api::StoreBatch { nodes, edges, files: &files, ..Default::default() };
    let mut project = FakeProject::with_rows(format!("/{label}"), &rows).unwrap();
    for file in files {
        project.sources.insert(project.root.join(file.path), "", file.modified_at);
    }
    project
}

/// Seed exactly the supplied files, including files with no graph nodes.
pub fn source_project(label: &str, sources: &[(&str, &str)], nodes: &[Node], edges: &[Edge]) -> FakeProject {
    let files: Vec<_> = sources.iter().map(|(path, text)| source_record(path, text, 1)).collect();
    let rows = graph_api::StoreBatch { nodes, edges, files: &files, ..Default::default() };
    let mut project = FakeProject::with_rows(std::path::Path::new("/").join(label), &rows).unwrap();
    for (path, text) in sources {
        project.sources.insert(project.root.join(path), *text, 1000);
    }
    project
}
