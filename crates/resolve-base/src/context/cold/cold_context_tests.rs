use super::ColdContext;
use ::shared::{Edge, EdgeKind, FileRecord, Language, ReferenceKind, UnresolvedReference};

#[test]
fn workers_can_share_cold_context() {
    fn require_send_sync<T: Send + Sync>() {}
    require_send_sync::<ColdContext>();
}

pub(super) fn file(path: &str, level: Option<&str>) -> FileRecord {
    FileRecord {
        path: path.into(),
        test_level: level.map(str::to_owned),
        language: Language::Rust,
        content_hash: String::new(),
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: None,
        reads_env: None,
    }
}

pub(super) fn edge(kind: EdgeKind, target: &str) -> Edge {
    Edge {
        source: "child".into(),
        target: target.into(),
        kind,
        line: None,
        column: None,
        metadata: None,
        provenance: None,
    }
}

pub(super) fn reference(id: i64, name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "child".into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Implements),
        row_id: Some(id),
        line: 1,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        ..Default::default()
    }
}
