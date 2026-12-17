//! Node, edge and file fixtures shared by graph integration targets. Each target uses a subset.

use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::FileRecord;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

use shared_model::fixtures::node;

/// The fork's `tNode`: name and qualified name are the id, the file `src/<id>.ts`, line 1.
pub fn t_node(id: &str, kind: NodeKind) -> Node {
    node(id, kind, id, id, &format!("src/{id}.ts"), Language::Typescript, 1)
}

/// An edge with no metadata, column or provenance.
pub fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, metadata: None, line, column: None, provenance: None }
}

/// A tracked file in `language`.
pub fn file(path: &str, language: Language) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: String::new(),
        language,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: None,
    }
}
