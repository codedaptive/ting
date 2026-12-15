use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use extract_base::tree_sitter::{extract_tree_sitter, extract_tree_sitter_timed, extract_tree_sitter_with};
use shared_model::{ExtractionError, Severity};
use std::{cell::Cell, rc::Rc};
use extract_probes::{CancelOnFirstVisit, CancelDuringValueFlush};

const SOURCE: &str = "fn a() { b(); } fn b() {}";

#[test]
fn cancellation_stops_visits_before_or_during_the_walk() {
    let config = CancelOnFirstVisit(Rc::new(Cell::new(0)));
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(
        extract_tree_sitter_with("src/test.rs", SOURCE, &config, &cancel, 1, true, None).unwrap_err(),
        KernelError::Cancelled
    );
    assert_eq!(config.0.get(), 0);

    let calls = Rc::new(Cell::new(0));
    let config = CancelOnFirstVisit(Rc::clone(&calls));
    let result = extract_tree_sitter_with("src/test.rs", SOURCE, &config, &ExtractCancel::new(), 42, true, None);
    assert_eq!(result.unwrap_err(), KernelError::Cancelled);
    assert_eq!(calls.get(), 1);
    assert_eq!(
        extract_tree_sitter_timed("src/test.rs", SOURCE, &config, &ExtractCancel::new()).unwrap_err(),
        KernelError::Cancelled
    );
}

#[test]
fn zut_cancellation_during_value_ref_flush_returns_cancelled() {
    let cancel = ExtractCancel::new();
    let extractor = CancelDuringValueFlush {
        cancel: cancel.clone(),
        after_root_visit: Cell::new(false),
        language_calls: Cell::new(0),
    };
    let result = extract_tree_sitter_with("src/test.nix", "{}", &extractor, &cancel, 1_700_000_000_123, true, None);
    assert!(matches!(result, Err(KernelError::Cancelled)), "{result:?}");
}

#[test]
fn wrapper_discards_partial_results_and_reports_cancellation() {
    let config = CancelOnFirstVisit(Rc::new(Cell::new(0)));
    let result = extract_tree_sitter("src/test.rs", SOURCE, &config);

    assert!(result.nodes.is_empty());
    assert!(result.edges.is_empty());
    assert!(result.unresolved_references.is_empty());
    assert_eq!(
        result.errors,
        vec![ExtractionError {
            message: "Parse error: extraction cancelled".into(),
            file_path: Some("src/test.rs".to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }]
    );
}
