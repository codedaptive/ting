use index_extract::append_frameworks;
use std::sync::{Arc, Mutex};

use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use resolve_scope_data::RustMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared::{Edge, EdgeKind, ExtractionError, ExtractionResult, Language, Node, NodeKind, ReferenceKind, Severity};

struct Fake {
    name: &'static str,
    panic: bool,
    seen: Mutex<Vec<(String, String)>>,
}

impl Fake {
    fn new(name: &'static str, panic: bool) -> Arc<Self> {
        Arc::new(Self { name, panic, seen: Mutex::new(Vec::new()) })
    }
}

impl FrameworkResolver for Fake {
    fn name(&self) -> &str {
        self.name
    }
    fn languages(&self) -> Option<&[Language]> {
        None
    }
    fn detect(&self, _: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(true)
    }
    fn resolve(&self, _: &UnresolvedRef, _: &dyn ResolutionContext, _: &RustMemo) -> Option<ResolvedRef> {
        None
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        self.seen.lock().unwrap().push((file.into(), content.into()));
        if self.panic {
            panic!("boom");
        }
        let id = format!("{}:{file}", self.name);
        let node = Node {
            id: id.clone(),
            kind: NodeKind::Route,
            name: self.name.into(),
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
            reference_name: self.name.into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1,
            column: 0,
            file_path: file.into(),
            language: Language::Swift,
            candidates: None,
            row_id: None,
            name_tail: None,
        };
        FrameworkExtractionResult {
            nodes: vec![node],
            references: vec![reference],
            ..FrameworkExtractionResult::default()
        }
    }
}

#[test]
fn rit_a_panicking_framework_preserves_other_results_and_appends_one_warning() {
    let file = "Sources/App.swift";
    let source = "func app() {}";
    let a = Fake::new("A", false);
    let b = Fake::new("B", true);
    let c = Fake::new("C", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![a.clone(), b.clone(), c.clone()];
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
    let mut result = ExtractionResult {
        errors: vec![language_error.clone()],
        edges: vec![edge.clone()],
        duration_ms: 37.625,
        ..ExtractionResult::default()
    };
    append_frameworks(&mut result, file, source, Language::Swift, &frameworks);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert_eq!(result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert!(result
        .unresolved_references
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
    assert_eq!(result.duration_ms, 37.625);
    for fake in [&a, &b, &c] {
        assert_eq!(*fake.seen.lock().unwrap(), [(file.into(), source.into())]);
    }
}
