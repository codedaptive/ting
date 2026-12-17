// codechi:test rit
use std::sync::Arc;

use super::append_frameworks::append_frameworks;
use super::index_test_support::Fake;
use ::resolve::frameworks::FrameworkResolver;
use ::shared::{Edge, EdgeKind, ExtractionError, ExtractionResult, Language, Severity};

#[test]
fn rit_a_panicking_framework_preserves_other_results_and_appends_one_warning() {
    let file = "Sources/App.swift";
    let source = "func app() {}";
    let a = Fake::new("A", false);
    let b = Fake::new("B", true);
    let c = Fake::new("C", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![a.clone(), b.clone(), c.clone()];
    let language_error = ExtractionError {
        message: "language warning".into(), file_path: Some(file.into()), line: Some(2), column: Some(3),
        severity: Severity::Warning, code: Some("language".into()),
    };
    let edge = Edge { source: "a".into(), target: "b".into(), kind: EdgeKind::Contains,
        metadata: None, line: Some(1), column: Some(0), provenance: None };
    let mut result = ExtractionResult { errors: vec![language_error.clone()], edges: vec![edge.clone()],
        duration_ms: 37.625, ..ExtractionResult::default() };
    append_frameworks(&mut result, file, source, Language::Swift, &frameworks);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert_eq!(result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert!(result.unresolved_references.iter().all(|r| r.file_path.as_deref() == Some(file) && r.language == Some(Language::Swift)));
    assert_eq!(result.errors, vec![language_error, ExtractionError {
        message: "Framework extractor 'B' failed: boom".into(), file_path: Some(file.into()),
        line: None, column: None, severity: Severity::Warning, code: None,
    }]);
    assert_eq!(result.edges, vec![edge]);
    assert_eq!(result.duration_ms, 37.625);
    for fake in [&a, &b, &c] {
        assert_eq!(*fake.seen.lock().unwrap(), [(file.into(), source.into())]);
    }
}

#[test]
fn no_frameworks_leaves_the_complete_result_unchanged() {
    let mut result = ExtractionResult { duration_ms: 37.625, errors: vec![ExtractionError {
        message: "language".into(), file_path: Some("a.swift".into()), line: Some(1), column: Some(2),
        severity: Severity::Error, code: Some("parse_error".into()),
    }], ..ExtractionResult::default() };
    let before = result.clone();
    append_frameworks(&mut result, "a.swift", "source", Language::Swift, &[]);
    assert_eq!(result, before);
}
