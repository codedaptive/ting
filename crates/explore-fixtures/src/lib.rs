//! Temporary trees for canonical path checks and in-memory project reads.
use graph_data::StoreBatch;
use shared::test_support::TempDir;
use shared_model::{FileRecord, Node};
use std::path::{Path, PathBuf};

/// One indexed definition for delivery and catch-up tests.
pub const ALPHA_SOURCE: &str = "export function alphaFlow() { return 1; }\n";

/// A computed handler lookup that cannot be followed statically.
pub const DYNAMIC_SOURCE: &str = "function alpha(action) {\n  this.handlers[action.type](action);\n}";

/// The source tree lives as long as its owner. Use its row batch with the caller's project.
pub struct IndexedSource<'a> {
    pub dir: TempDir,
    pub path: PathBuf,
    pub text: &'a str,
    pub record: FileRecord,
    node: &'a Node,
}

impl IndexedSource<'_> {
    /// Return the single definition and the record for the file that contains it.
    pub fn rows(&self) -> StoreBatch<'_> {
        StoreBatch {
            nodes: std::slice::from_ref(self.node),
            files: std::slice::from_ref(&self.record),
            ..Default::default()
        }
    }
}

/// Write the source for containment and revision checks and compute its indexed metadata.
pub fn indexed_source<'a>(node: &'a Node, source: &'a str) -> IndexedSource<'a> {
    let relative = Path::new(&node.file_path);
    assert!(!relative.as_os_str().is_empty());
    assert!(relative.components().all(|part| matches!(part, std::path::Component::Normal(_))));
    let dir = TempDir::new("explore-source");
    let path = dir.join(&node.file_path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, source).unwrap();
    let record = FileRecord {
        path: node.file_path.clone(),
        content_hash: source_model::hash_content(source),
        language: node.language,
        size: source.len() as u64,
        modified_at: 1000,
        indexed_at: 1000,
        node_count: 1,
        errors: None,
        generated: Some(false),
    };
    IndexedSource { dir, path, text: source, record, node }
}
