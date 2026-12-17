// codechi:test rit
use super::{extract_tree_sitter_with, test_support::Config, ExtractorContext, LanguageExtractor, LanguageHooks};
use crate::{ExtractCancel, KernelError};
use ::shared::{EdgeKind, ExtractionError, ExtractionResult, Language, NodeKind, ReferenceKind, Severity};
use std::cell::Cell;
use std::rc::Rc;
use tree_sitter::Node;

const SOURCE: &str = "fn first() { second(); } fn second() { third(); } fn third() {}";

/// `third` is passed as a value, so only the final `flush_fn_refs` emits its reference (a `FunctionRef`).
const FN_REF_SOURCE: &str = "fn first() { second(third); } fn second() {} fn third() {}";

#[test]
fn zut_already_set_token_returns_cancelled() {
    let cancel = ExtractCancel::new();
    cancel.set();
    let result = extract_tree_sitter_with("src/test.rs", SOURCE, &Config::default(), &cancel, 1_700_000_000_123, true, None);
    assert!(matches!(result, Err(KernelError::Cancelled)));
}

fn never_cancelled(source: &str) -> ExtractionResult {
    extract_tree_sitter_with("src/test.rs", source, &Config::default(), &ExtractCancel::new(), 1_700_000_000_123, true, None)
        .expect("a token nobody sets never cancels")
}

fn node_list(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().map(|n| (n.kind, n.name.as_str())).collect()
}

/// Each unresolved reference as (kind, called name, name of the node it is from).
fn ref_list(result: &ExtractionResult) -> Vec<(ReferenceKind, &str, &str)> {
    result
        .unresolved_references
        .iter()
        .map(|r| {
            let from = result.nodes.iter().find(|n| n.id == r.from_node_id).map_or("?", |n| n.name.as_str());
            (r.reference_kind, r.reference_name.as_str(), from)
        })
        .collect()
}

const VALUE_READ_SOURCE: &str = "const OTHER_LIMIT: u32 = 1;\nfn reader() { consume(OTHER_LIMIT); }\n";

fn value_read_edges(result: &ExtractionResult) -> Vec<(&str, &str, Option<&serde_json::Value>)> {
    result.edges.iter().filter(|edge| edge.kind == EdgeKind::References).map(|edge| {
        let source = result.nodes.iter().find(|node| node.id == edge.source).unwrap();
        let target = result.nodes.iter().find(|node| node.id == edge.target).unwrap();
        (source.name.as_str(), target.name.as_str(), edge.metadata.as_ref().and_then(|m| m.get("valueRef")))
    }).collect()
}

#[test]
fn zut_value_switch_enabled_walk_emits_file_constant_value_read() {
    let result = extract_tree_sitter_with(
        "src/test.rs", VALUE_READ_SOURCE, &crate::rust::RustExtractor, &ExtractCancel::new(), 1_700_000_000_123, true, None,
    ).unwrap();
    assert_eq!(value_read_edges(&result), [("reader", "OTHER_LIMIT", Some(&serde_json::Value::Bool(true)))]);
}

#[test]
fn zut_value_switch_disabled_walk_omits_file_constant_value_read() {
    let result = extract_tree_sitter_with(
        "src/test.rs", VALUE_READ_SOURCE, &crate::rust::RustExtractor, &ExtractCancel::new(), 1_700_000_000_123, false, None,
    ).unwrap();
    assert_eq!(value_read_edges(&result), []);
}

#[test]
fn zut_every_node_carries_the_given_updated_at() {
    let result = never_cancelled(SOURCE);
    assert!(result.nodes.len() > 1);
    for node in &result.nodes {
        assert_eq!(node.updated_at, 1_700_000_000_123, "{}", node.name);
    }
}

#[test]
fn zut_the_walk_leaves_duration_ms_zero() {
    let result = never_cancelled(SOURCE);
    assert_eq!(result.duration_ms, 0.0);
}

#[test]
fn zut_never_set_token_extracts_declarations_and_calls() {
    let result = never_cancelled(SOURCE);
    assert_eq!(
        node_list(&result),
        [
            (NodeKind::File, "test.rs"),
            (NodeKind::Function, "first"),
            (NodeKind::Function, "second"),
            (NodeKind::Function, "third"),
        ]
    );
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    assert_eq!(ref_list(&result), [(calls, "second", "first"), (calls, "third", "second")]);
    assert!(result.errors.is_empty(), "{:?}", result.errors);
}

#[test]
fn zut_never_set_token_flushes_function_value_references() {
    let result = never_cancelled(FN_REF_SOURCE);
    assert_eq!(
        ref_list(&result),
        [
            (ReferenceKind::Edge(EdgeKind::Calls), "second", "first"),
            (ReferenceKind::FunctionRef, "third", "first"),
        ]
    );
}

#[test]
fn zut_never_set_token_reports_a_parse_with_no_symbols() {
    let result = never_cancelled("let = ;");
    assert_eq!(node_list(&result), [(NodeKind::File, "test.rs")]);
    assert_eq!(
        result.errors,
        [ExtractionError {
            message: "src/test.rs: parse produced no symbols (tree has errors) — the file is indexed but contributes nothing to the graph".into(),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Warning,
            code: Some("parse_error".into()),
        }]
    );
}

struct CancelDuringValueFlush {
    config: Config,
    cancel: ExtractCancel,
    after_root_visit: Cell<bool>,
    language_calls: Cell<usize>,
}

impl LanguageExtractor for CancelDuringValueFlush {
    fn grammar(&self) -> tree_sitter::Language {
        self.config.grammar()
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
        config: Config::default(),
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
fn zut_cancellation_in_hook_stops_the_walk_after_one_visit() {
    let calls = Rc::new(Cell::new(0));
    let config = Config {
        hooks: Box::new(CancelOnFirstVisit(Rc::clone(&calls))),
        ..Default::default()
    };
    let result = extract_tree_sitter_with("src/test.rs", SOURCE, &config, &ExtractCancel::new(), 1_700_000_000_123, true, None);
    assert!(matches!(result, Err(KernelError::Cancelled)));
    assert_eq!(calls.get(), 1);
}
