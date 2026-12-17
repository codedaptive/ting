use ::tool_support_symbols::{neighbour_answer, NeighbourSide};
use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use graph_reader::contracts::rows::edge;
use crate::indexed_graph::graph_project;
use ::project_fake::test_graph::symbol;
use serde_json::{json, Value};

fn answer(nodes: &[Node], edges: &[::shared_model::Edge], args: Value) -> String {
    let project = graph_project("neighbour-focus", nodes, edges);
    let result = neighbour_answer(
        &project.open(),
        args.as_object().unwrap(),
        NeighbourSide::Callers,
    );
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

fn rit_nav_rework_inside_and_outside_are_capped_independently_with_relationship_labels() {
    let nodes = [
        symbol("target", NodeKind::Function, "target", "src/target.rs", 1),
        symbol("a", NodeKind::Function, "a", "src/a.rs", 2),
        symbol("b", NodeKind::Function, "b", "src/b.rs", 3),
        symbol("c", NodeKind::Function, "c", "srcx/c.rs", 4),
        symbol("d", NodeKind::Function, "d", "srcx/d.rs", 5),
    ];
    let edges = [
        edge("a", "target", EdgeKind::Calls, None),
        edge("b", "target", EdgeKind::Calls, None),
        edge("c", "target", EdgeKind::Imports, None),
        edge("d", "target", EdgeKind::Imports, None),
    ];
    let text = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "limit":1.5, "__cgSessionFocus":["src"]}),
    );
    assert_eq!(text, "**Callers of target (1 found)**\n\n- a (function) - src/a.rs:2\n\n> Showing 1.5 of 2 callers; pass `limit` (up to 100) to widen.\n\n## Outside focus (2)\n\n- c (function) - srcx/c.rs:4 — via import\n- … +0.5 more (pass `limit` to widen)\n\nMay be missing edges: cut short by the limit of 1.5\nIndex: no revision write 1");
}

fn rit_nav_rework_grouped_definitions_keep_empty_inside_wording_and_file_filter_notes() {
    let nodes = [
        symbol("one", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("two", NodeKind::Function, "target", "lib/b.rs", 2),
        symbol("caller", NodeKind::Function, "caller", "lib/c.rs", 3),
    ];
    let edges = [edge("caller", "one", EdgeKind::Calls, None)];
    let all = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "__cgSessionFocus":["src"]}),
    );
    assert!(
        all.contains("- (no callers found inside the focus)\n\n## Outside focus (1)"),
        "{all}"
    );
    assert!(
        all.contains("**target** (function) — lib/b.rs:2\n- (no callers found in the index)"),
        "{all}"
    );
    let narrowed = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "file":"src/a.rs", "__cgSessionFocus":["src"]}),
    );
    assert!(
        narrowed.starts_with("**Callers of target (0 found)**"),
        "{narrowed}"
    );
    assert!(
        narrowed.contains("## Outside focus (1)") && !narrowed.contains("Aggregated results"),
        "{narrowed}"
    );
    let bad_file = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "file":"missing.rs", "__cgSessionFocus":["src"]}),
    );
    assert!(bad_file.contains("## Outside focus (1)"));
    assert!(bad_file.ends_with("no definition of \"target\" matches file \"missing.rs\" — showing all definitions instead.\n\nComplete.\nIndex: no revision write 1"), "{bad_file}");
}

fn rit_neighbour_outside_focus_keeps_declarations_and_omits_recursion() {
    let nodes = [
        symbol("f", NodeKind::Function, "factorial", "lib/math.rs", 1),
        symbol("inside", NodeKind::Function, "inside", "src/main.rs", 3),
        symbol("outside", NodeKind::Function, "outside", "lib/other.rs", 4),
    ];
    let mut self_edge = edge("f", "f", EdgeKind::Calls, None);
    self_edge.line = Some(2);
    let mut inside_edge = edge("inside", "f", EdgeKind::Calls, None);
    inside_edge.line = Some(8);
    let mut outside_edge = edge("outside", "f", EdgeKind::Imports, None);
    outside_edge.line = Some(9);
    let text = answer(&nodes, &[self_edge, inside_edge, outside_edge], json!({"symbol":"factorial", "__cgSessionFocus":["src"]}));
    assert!(text.contains("- inside (function) - src/main.rs:8"), "{text}");
    assert!(text.contains("- factorial (function) - lib/math.rs:1"), "{text}");
    assert!(text.contains("- outside (function) - lib/other.rs:4 — via import"), "{text}");
    assert!(!text.contains("calls itself"), "{text}");
}

fn rit_fractional_callee_notices_keep_the_number_without_applying_focus() {
    let nodes = [
        symbol("a", NodeKind::Function, "a", "lib/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/b.rs", 2),
        symbol("c", NodeKind::Function, "c", "lib/c.rs", 3),
    ];
    let edges = [
        edge("a", "b", EdgeKind::Calls, None),
        edge("a", "c", EdgeKind::Calls, None),
    ];
    let project = graph_project("callee-fraction", &nodes, &edges);
    let args = json!({"symbol":"a", "limit":1.5, "__cgSessionFocus":["src"]});
    let result = neighbour_answer(
        &project.open(),
        args.as_object().unwrap(),
        NeighbourSide::Callees,
    );
    assert!(!result.is_error);
    assert!(
        result.content[0]
            .text
            .ends_with("\n\n> Showing 1.5 of 2 callees; pass `limit` (up to 100) to widen.\n\nIndex: no revision write 1"),
        "{}",
        result.content[0].text
    );
    assert!(!result.content[0].text.contains("Outside focus"));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_nav_rework_inside_and_outside_are_capped_independently_with_relationship_labels,
        rit_nav_rework_grouped_definitions_keep_empty_inside_wording_and_file_filter_notes,
        rit_neighbour_outside_focus_keeps_declarations_and_omits_recursion,
        rit_fractional_callee_notices_keep_the_number_without_applying_focus,
    );
}
