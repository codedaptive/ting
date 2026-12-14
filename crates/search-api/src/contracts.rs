//! Checks for a catalog containing one definition with and without a sidecar.
use crate::{Node, NodeKind, SearchRead};

/// A single searchable definition with two distinct name segments.
pub fn definition() -> Node {
    Node {
        id: "parse".into(), name: "parseWidget".into(), qualified_name: "parseWidget".into(),
        file_path: "widget.rs".into(), kind: NodeKind::Function, language: shared_model::Language::Rust,
        start_line: 1, end_line: 2, start_column: 0, end_column: 1, updated_at: 1000,
        docstring: None, signature: None, visibility: None, is_exported: Some(false), is_async: Some(false),
        is_static: Some(false), is_abstract: Some(false), decorators: None, type_parameters: None, return_type: None,
    }
}

/// Check filtering, limits, exact names, context and evidence with no full-text index.
pub fn reads(search: &dyn SearchRead) {
    let node = definition();
    let name = &node.name;
    let names = std::slice::from_ref(name);
    let kinds = &[NodeKind::Function];
    let hits = search.search_nodes(name, kinds, 1).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].node.id, node.id);
    assert!(hits[0].score.is_finite());
    assert!(search.search_nodes(name, &[], 0).unwrap().is_empty());
    assert!(search.search_nodes(name, &[NodeKind::Class], 1).unwrap().is_empty());
    assert_eq!(search.search_nodes_js_limit(name, &[], 1.0).unwrap()[0].node.id, node.id);
    assert_eq!(search.search_nodes_js_limit_raw_kind(name, Some("function"), 1.0).unwrap().len(), 1);
    assert!(search.search_nodes_js_limit_raw_kind(name, Some("Function"), 1.0).unwrap().is_empty());
    assert_eq!(search.search_nodes_js_limit(name, &[], f64::NAN).unwrap_err(), "datatype mismatch");
    assert_eq!(search.search_nodes_js_limit_raw_kind(name, Some("unknown"), 2.5).unwrap_err(), "datatype mismatch");
    assert!(search.context_search_nodes(name, &[NodeKind::Class], 1).unwrap().is_empty());
    assert_eq!(search.context_search_nodes(name, kinds, 1).unwrap()[0].node.id, node.id);
    assert_eq!(search.context_exact_matches(names, kinds, 1).unwrap()[0].node.id, node.id);
    assert!(search.context_exact_matches(&[], kinds, 1).unwrap().is_empty());
    assert!(search.segment_matches(&["parse".into(), "widget".into()], 0).unwrap().is_empty());
    assert!(!search.has_sidecar());
    assert!(search.unseen_explore_names(&["absent".into()]).unwrap().is_empty());
    assert!(search.deprioritized_paths().is_none());
    assert!(!search.project_name_tokens().unwrap().contains("unrelated"));
    assert!(!search.is_name_segment_vocab_empty().unwrap());
    assert_eq!(search.segment_matches(&["parse".into(), "widget".into()], 1).unwrap()[0].name, *name);
    assert!(search.segment_matches(&["widget".into()], 1).unwrap().is_empty());
    assert_eq!(search.context_segment_seeds("parse widget").unwrap(), names);
    let miss = search.explore_miss_diagnostics("widget zzzabsent").unwrap();
    assert_eq!(miss.matched, ["widget"]);
    assert_eq!(miss.unmatched, ["zzzabsent"]);
    assert!(!miss.full_text);
}

/// This word is present only in the definition's documentation.
pub fn documented() -> Node {
    Node { docstring: Some("Decodes marigold records".into()), ..definition() }
}

/// Check the same live catalog with a text index and a package named orchard.
pub fn indexed(search: &dyn SearchRead) {
    assert!(search.has_sidecar());
    let tokens = search.project_name_tokens().unwrap();
    assert!(tokens.contains("orchard"));
    assert!(!tokens.contains("unrelated"));
    let names = ["parseWidget", "marigold", "zzzabsent", "zzzabsent", ""].map(String::from);
    assert_eq!(search.unseen_explore_names(&names).unwrap(), ["zzzabsent"]);
    let miss = search.explore_miss_diagnostics("marigold zzzabsent").unwrap();
    assert!(miss.full_text);
    assert_eq!(miss.matched, ["marigold"]);
    assert_eq!(miss.unmatched, ["zzzabsent"]);
    assert_eq!(search.search_nodes("marigold", &[], 1).unwrap()[0].node.id, "parse");
}
