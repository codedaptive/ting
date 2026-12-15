use extract_base::sfc::{fold_script_result, ScriptFold};
use ::extract_base::markup::markup_node;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::Severity;
use ::shared_model::UnresolvedReference;

fn node(id: &str, kind: NodeKind, line: u32) -> Node {
    let mut n = markup_node(id.into(), kind, id, id.into(), "a.vue", Language::Typescript, 0);
    (n.start_line, n.end_line) = (line, line);
    n
}

fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, metadata: None, line, column: None, provenance: None }
}

fn reference(from: &str, name: &str, kind: ReferenceKind, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind,
        line,
        column: 2,
        file_path: None,
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
        ..Default::default()
    }
}

/// A block holding a file node, a class with a method, a top-level constant and a function, the calls each makes,
/// and an import.
fn block() -> ExtractionResult {
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    ExtractionResult {
        nodes: vec![
            node("file:a.vue", NodeKind::File, 1),
            node("class:C", NodeKind::Class, 2),
            node("method:m", NodeKind::Method, 3),
            node("constant:data", NodeKind::Constant, 5),
            node("function:f", NodeKind::Function, 6),
        ],
        edges: vec![
            edge("file:a.vue", "class:C", EdgeKind::Contains, None),
            edge("class:C", "method:m", EdgeKind::Contains, None),
            edge("file:a.vue", "x", EdgeKind::Calls, Some(1)),
            edge("constant:data", "y", EdgeKind::Calls, Some(0)),
            edge("file:a.vue", "z", EdgeKind::Imports, Some(1)),
        ],
        unresolved_references: vec![
            reference("file:a.vue", "useFetch", calls, 1),
            reference("constant:data", "load", calls, 5),
            reference("file:a.vue", "vue", ReferenceKind::Edge(EdgeKind::Imports), 1),
            reference("function:f", "inner", calls, 6),
        ],
        errors: vec![ExtractionError {
            message: "e".into(),
            file_path: None,
            line: Some(2),
            column: None,
            severity: Severity::Warning,
            code: None,
        }],
        duration_ms: 1.0,
        ..Default::default()
    }
}

fn fold(per_instance: bool) -> ExtractionResult {
    let fold = ScriptFold {
        file_path: "a.vue".into(),
        component_id: "component:c".into(),
        line_offset: 10,
        language: Language::Vue,
        per_instance,
    };
    let mut sink = ExtractionResult::default();
    fold_script_result(block(), &fold, &mut sink);
    sink
}

#[test]
fn drops_the_block_file_and_moves_the_rest_down_into_the_component() {
    let sink = fold(false);
    let ids: Vec<&str> = sink.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["class:C", "method:m", "constant:data", "function:f"]);
    assert!(sink.nodes.iter().all(|n| n.language == Language::Vue));
    assert_eq!(sink.nodes[0].start_line, 12);
    let contains: Vec<(&str, &str)> =
        sink.edges.iter().filter(|e| e.kind == EdgeKind::Contains).map(|e| (e.source.as_str(), e.target.as_str())).collect();
    assert_eq!(contains, [("component:c", "class:C"), ("component:c", "constant:data"), ("component:c", "function:f"), ("class:C", "method:m")]);
    let lines: Vec<Option<u32>> = sink.edges.iter().filter(|e| e.kind != EdgeKind::Contains).map(|e| e.line).collect();
    assert_eq!(lines, [Some(11), Some(0), Some(11)], "a 0 line stays 0");
    assert!(sink.unresolved_references.iter().all(|r| r.file_path.as_deref() == Some("a.vue") && r.language == Some(Language::Vue)));
    assert_eq!(sink.unresolved_references[0].line, 11);
    assert_eq!(sink.errors[0].line, Some(12));
}

#[test]
fn a_module_level_block_keeps_its_calls_on_the_file() {
    let sink = fold(false);
    let froms: Vec<&str> = sink.unresolved_references.iter().map(|r| r.from_node_id.as_str()).collect();
    assert_eq!(froms, ["file:a.vue", "constant:data", "file:a.vue", "function:f"]);
    assert_eq!(sink.edges.iter().find(|e| e.target == "x").map(|e| e.source.as_str()), Some("file:a.vue"));
}

#[test]
fn a_per_instance_block_gives_its_top_level_doing_to_the_component() {
    let sink = fold(true);
    let froms: Vec<&str> = sink.unresolved_references.iter().map(|r| r.from_node_id.as_str()).collect();
    assert_eq!(froms, ["component:c", "component:c", "file:a.vue", "function:f"], "imports and nested calls stay");
    let source = |target: &str| sink.edges.iter().find(|e| e.target == target).map(|e| e.source.clone());
    assert_eq!(source("x").as_deref(), Some("component:c"));
    assert_eq!(source("y").as_deref(), Some("component:c"));
    assert_eq!(source("z").as_deref(), Some("file:a.vue"));
}
