use shared_model::*;

pub(super) fn node(id: &str, name: &str, path: &str) -> Node {
    Node {
        id: id.into(),
        name: name.into(),
        kind: NodeKind::Function,
        qualified_name: format!("{path}::{name}"),
        language: Language::Rust,
        file_path: path.into(),
        start_line: 1,
        end_line: 3,
        start_column: 0,
        end_column: 1,
        updated_at: 123,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: Some(false),
        is_async: Some(false),
        is_static: Some(false),
        is_abstract: Some(false),
        decorators: None,
        type_parameters: None,
        return_type: None,
    }
}

pub(super) fn edge(source: &str, target: &str, line: u32) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(line),
        column: None,
        provenance: None,
    }
}

pub(super) fn file(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("hash-{path}"),
        language: Language::Rust,
        size: 10,
        modified_at: 42,
        indexed_at: 123,
        node_count: 1,
        errors: None,
        generated: Some(false),
    }
}

pub(super) fn issue(path: &str, codes: &[&str]) -> FileRecord {
    let errors = codes
        .iter()
        .map(|code| ExtractionError {
            severity: Severity::Warning,
            code: Some((*code).into()),
            message: code.to_string(),
            line: None,
            column: None,
            file_path: None,
        })
        .collect();
    FileRecord { node_count: 0, errors: Some(errors), ..file(path) }
}

pub(super) fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "a".into(),
        reference_name: name.into(),
        file_path: Some("a.rs".into()),
        language: Some(Language::Rust),
        line: 2,
        row_id: Some(999),
        ..Default::default()
    }
}
