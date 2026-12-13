use extract_base_context::{ExtractorContext, LanguageExtractor, LanguageHooks};
use extract_base_control::{ExtractCancel, KernelError};
use extract_base_walker::{extract_tree_sitter, extract_tree_sitter_timed, extract_tree_sitter_with};
use shared::{ExtractionError, Language, Severity};
use std::{cell::Cell, rc::Rc};
use tree_sitter::Node;
const SOURCE: &str = "fn a() { b(); } fn b() {}";

impl LanguageExtractor for CancelOnFirstVisit {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("rust").unwrap()
    }
    fn language(&self) -> Language {
        Language::Rust
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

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

struct CancelDuringValueFlush {
    cancel: ExtractCancel,
    after_root_visit: Cell<bool>,
    language_calls: Cell<usize>,
}

impl LanguageExtractor for CancelDuringValueFlush {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("rust").unwrap()
    }

    fn language(&self) -> Language {
        if self.after_root_visit.get() {
            let calls = self.language_calls.get() + 1;
            self.language_calls.set(calls);
            // Nix has no function-ref spec: call 1 is the consumed-root scan,
            // call 2 is flush_fn_refs, and call 3 is flush_value_refs.
            if calls == 3 {
                self.cancel.set();
            }
        }
        Language::Nix
    }

    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

impl LanguageHooks for CancelDuringValueFlush {
    fn visit_node(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        self.after_root_visit.set(true);
        true
    }
}

#[test]
fn zut_cancellation_during_value_ref_flush_returns_cancelled() {
    let cancel = ExtractCancel::new();
    let extractor = CancelDuringValueFlush {
        cancel: cancel.clone(),
        after_root_visit: Cell::new(false),
        language_calls: Cell::new(0),
    };
    let result = extract_tree_sitter_with("src/test.rs", "", &extractor, &cancel, 1_700_000_000_123, true, None);
    assert!(matches!(result, Err(KernelError::Cancelled)), "{result:?}");
}

struct CancelOnFirstVisit(Rc<Cell<usize>>);

impl LanguageHooks for CancelOnFirstVisit {
    fn visit_node(&self, _node: Node, ctx: &mut ExtractorContext) -> bool {
        self.0.set(self.0.get() + 1);
        ctx.cancel.set();
        false
    }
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
