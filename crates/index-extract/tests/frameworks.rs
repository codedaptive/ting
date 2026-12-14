use index_extract::extract_one;
use source_memory::MemorySource;
use resolve_framework_api::FrameworkExtractionResult;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Edge, EdgeKind, ExtractionError, ExtractionResult, Language, Node, NodeKind, ReferenceKind, Severity};

fn contribution(name: &str, file: &str) -> (Node, UnresolvedRef) {
    let id = format!("{name}:{file}");
    let node = Node {
        id: id.clone(),
        kind: NodeKind::Route,
        name: name.into(),
        qualified_name: id.clone(),
        file_path: file.into(),
        language: Language::Swift,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    };
    let reference = UnresolvedRef {
        from_node_id: id,
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 0,
        file_path: file.into(),
        language: Language::Swift,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    (node, reference)
}

#[test]
fn framework_failures_preserve_other_contributions() {
    let file = "Sources/App.swift";
    let source = "func app() {}";
    let frameworks = |path: &str, text: &str, language: Language| {
        assert_eq!((path, text, language), (file, source, Language::Swift));
        let (nodes, references) = ["A", "C"].map(|name| contribution(name, file)).into_iter().unzip();
        FrameworkExtractionResult { nodes, references, failures: vec![("B".into(), "boom".into())] }
    };
    let language_error = ExtractionError {
        message: "language warning".into(),
        file_path: Some(file.into()),
        line: Some(2),
        column: Some(3),
        severity: Severity::Warning,
        code: Some("language".into()),
    };
    let edge = Edge {
        source: "a".into(),
        target: "b".into(),
        kind: EdgeKind::Contains,
        metadata: None,
        line: Some(1),
        column: Some(0),
        provenance: None,
    };
    let result = ExtractionResult {
        errors: vec![language_error.clone()],
        edges: vec![edge.clone()],
        duration_ms: 37.625,
        ..ExtractionResult::default()
    };
    let mut sources = MemorySource::default();
    let root = std::path::Path::new("/project");
    sources.insert(root.join(file), source, 1);
    let result = extract_one(&sources, root, file, &Default::default(), 42, frameworks, |_, _, _| Ok(result));
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert!(result
        .references
        .iter()
        .all(|r| r.file_path.as_deref() == Some(file) && r.language == Some(Language::Swift)));
    assert_eq!(
        result.errors,
        vec![
            language_error,
            ExtractionError {
                message: "Framework extractor 'B' failed: boom".into(),
                file_path: Some(file.into()),
                line: None,
                column: None,
                severity: Severity::Warning,
                code: None,
            }
        ]
    );
    assert_eq!(result.edges, vec![edge]);
    assert!(result.nodes.iter().all(|node| node.updated_at == 42));
}
