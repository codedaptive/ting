//! A script body's extraction merged into the file: lines, scope, re-kinded methods, re-owned locals' calls.

use ::extract_base::markup::{bare_ref, contains_edge, markup_node};
use ::shared_model::{EdgeKind, ExtractionResult, Language, Node, NodeKind};
use extract_cfml::blocks::BlockTarget;

fn node(id: &str, kind: NodeKind, name: &str, qualified: &str, line: u32) -> Node {
    let mut node = markup_node(id.into(), kind, name, qualified.into(), "M.cfc", Language::Cfscript, 0);
    node.start_line = line;
    node.end_line = line + 1;
    node
}

/// A body with a top-level function `configure` (holding closure `inner`), a top-level local `x`, and calls owned
/// by the function, the local, the body's file node and nobody.
fn body() -> ExtractionResult {
    let mut called = contains_edge("configure", "helper");
    called.line = Some(2);
    ExtractionResult {
        nodes: vec![
            node("file:M.cfc", NodeKind::File, "M.cfc", "M.cfc", 1),
            node("configure", NodeKind::Function, "configure", "configure", 1),
            node("inner", NodeKind::Function, "inner", "configure::inner", 2),
            node("x", NodeKind::Variable, "x", "x", 4),
        ],
        edges: vec![
            contains_edge("file:M.cfc", "configure"),
            contains_edge("configure", "inner"),
            contains_edge("file:M.cfc", "x"),
            called,
        ],
        unresolved_references: vec![
            bare_ref("configure", "a".into(), EdgeKind::Calls, 2, 0),
            bare_ref("x", "b".into(), EdgeKind::Calls, 4, 0),
            bare_ref("file:M.cfc", "c".into(), EdgeKind::Calls, 5, 0),
            bare_ref("", "d".into(), EdgeKind::Calls, 6, 0),
        ],
        ..ExtractionResult::default()
    }
}

#[test]
fn at_component_scope_top_level_functions_become_scoped_methods() {
    let mut result_file = shared_model::ExtractionResult::default();
    let mut extractor = BlockTarget { file_path: "M.cfc", language: Language::Cfml, result: &mut result_file };
    extractor.merge_script_result(body(), 10, "class-id", Some("ModuleConfig"));
    let nodes: Vec<(&str, NodeKind, &str, u32, u32)> = extractor
        .result
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n.kind, n.qualified_name.as_str(), n.start_line, n.end_line))
        .collect();
    assert_eq!(
        nodes,
        [
            ("configure", NodeKind::Method, "ModuleConfig::configure", 11, 12),
            ("inner", NodeKind::Function, "ModuleConfig::configure::inner", 12, 13),
            ("x", NodeKind::Variable, "ModuleConfig::x", 14, 15),
        ]
    );
    assert!(extractor.result.nodes.iter().all(|n| n.language == Language::Cfml));
    let edges: Vec<(&str, &str, Option<u32>)> =
        extractor.result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str(), e.line)).collect();
    assert_eq!(
        edges,
        [
            ("class-id", "configure", None),
            ("class-id", "inner", None),
            ("class-id", "x", None),
            ("configure", "inner", None),
            ("configure", "helper", Some(12)),
        ]
    );
    let refs: Vec<(&str, &str, u32)> = extractor
        .result
        .unresolved_references
        .iter()
        .map(|r| (r.reference_name.as_str(), r.from_node_id.as_str(), r.line))
        .collect();
    assert_eq!(refs, [("a", "configure", 12), ("b", "class-id", 14), ("c", "class-id", 15), ("d", "class-id", 16)]);
    assert!(extractor.result.unresolved_references.iter().all(|r| r.file_path.as_deref() == Some("M.cfc")));
}

#[test]
fn outside_a_component_functions_keep_their_kind_and_names() {
    let mut result_file = shared_model::ExtractionResult::default();
    let mut extractor = BlockTarget { file_path: "M.cfc", language: Language::Cfml, result: &mut result_file };
    extractor.merge_script_result(body(), 0, "fn-id", None);
    let configure = extractor.result.nodes.iter().find(|n| n.id == "configure").unwrap();
    assert_eq!((configure.kind, configure.qualified_name.as_str()), (NodeKind::Function, "configure"));
}
