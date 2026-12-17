use super::*;

fn site(source: &str, target: &str, kind: EdgeKind, line: u32) -> ::shared_model::Edge {
    row::edge(source, target, kind, Some(line))
}

#[test]
fn neighbour_callers_show_all_sites_once_per_caller() {
    let nodes = [
        shared_model::fixtures::node("log", NodeKind::Method, "log", "log", "src/report.ts", shared_model::Language::Rust, 2),
        shared_model::fixtures::node("build", NodeKind::Method, "build", "build", "src/report.ts", shared_model::Language::Rust, 8),
    ];
    let edges = [site("build", "log", EdgeKind::Calls, 9), site("build", "log", EdgeKind::Calls, 10)];
    let project = graph_project("neighbour-sites", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"log"}));
    assert!(text.contains("- build (method) - src/report.ts:9, 10"), "{text}");
    assert_eq!(text.matches("- build (method)").count(), 1);
}

#[test]
fn neighbour_callers_cap_a_busy_callers_sites_at_ten() {
    let nodes = [
        shared_model::fixtures::node("log", NodeKind::Function, "log", "log", "src/log.ts", shared_model::Language::Rust, 1),
        shared_model::fixtures::node("busy", NodeKind::Function, "busy", "busy", "src/busy.ts", shared_model::Language::Rust, 3),
    ];
    let edges: Vec<_> = (4..=33).map(|n| site("busy", "log", EdgeKind::Calls, n)).collect();
    let project = graph_project("neighbour-busy", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"log"}));
    assert!(text.contains("- busy (function) - src/busy.ts:4, 5, 6, 7, 8, 9, 10, 11, 12, 13, +20 more"), "{text}");
}

#[test]
fn neighbour_callers_without_site_lines_keep_the_declaration() {
    let nodes = [
        shared_model::fixtures::node("log", NodeKind::Function, "log", "log", "src/log.ts", shared_model::Language::Rust, 1),
        shared_model::fixtures::node("build", NodeKind::Function, "build", "build", "src/report.ts", shared_model::Language::Rust, 8),
    ];
    let project = graph_project("neighbour-no-site", &nodes, &[row::edge("build", "log", EdgeKind::Calls, None)]);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"log"}));
    assert!(text.contains("- build (function) - src/report.ts:8"), "{text}");
}

#[test]
fn neighbour_recursive_caller_uses_call_site() {
    let nodes = [shared_model::fixtures::node("f", NodeKind::Function, "factorial", "factorial", "src/math.ts", shared_model::Language::Rust, 1)];
    let project = graph_project("neighbour-recursive-caller", &nodes, &[site("f", "f", EdgeKind::Calls, 2)]);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"factorial"}));
    assert!(text.contains("- factorial (function) - src/math.ts:2 — calls itself"), "{text}");
}

#[test]
fn neighbour_recursive_callee_uses_declaration() {
    let nodes = [shared_model::fixtures::node("f", NodeKind::Function, "factorial", "factorial", "src/math.ts", shared_model::Language::Rust, 1)];
    let project = graph_project("neighbour-recursive-callee", &nodes, &[site("f", "f", EdgeKind::Calls, 2)]);
    let text = answer(&project, NeighbourSide::Callees, json!({"symbol":"factorial"}));
    assert!(text.contains("- factorial (function) - src/math.ts:1 — calls itself"), "{text}");
}

#[test]
fn neighbour_recursive_label_precedes_calls_itself() {
    let nodes = [shared_model::fixtures::node("f", NodeKind::Function, "factorial", "factorial", "src/math.ts", shared_model::Language::Rust, 1)];
    let project = graph_project("neighbour-recursive-label", &nodes, &[site("f", "f", EdgeKind::Imports, 2)]);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"factorial"}));
    assert!(text.contains("- factorial (function) - src/math.ts:2 — via import — calls itself"), "{text}");
}

#[test]
fn unlinked_read_failure_is_a_tool_failure() {
    let fixture = graph_project(
        "unlinked-read-failure",
        &[shared_model::fixtures::node("target", NodeKind::Function, "target", "target", "src/target.rs", shared_model::Language::Rust, 1)],
        &[],
    );
    let project = fixture;
    project.record_error(graph_data::GraphError::Unreadable("failed reference read".into()));
    let args = json!({"symbol": "target"}).as_object().unwrap().clone();

    let result = neighbour_answer(&project, &args, NeighbourSide::Callers);
    assert!(result.content[0].text.contains("failed reference read"));
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(result.content[0].text.starts_with("Error: Tool execution failed:"), "{}", result.content[0].text);
}

#[test]
fn neighbour_multi_definition_sections_show_call_sites() {
    let nodes = [
        shared_model::fixtures::node("a", NodeKind::Function, "target", "target", "src/a.ts", shared_model::Language::Rust, 1),
        shared_model::fixtures::node("b", NodeKind::Function, "target", "target", "src/b.ts", shared_model::Language::Rust, 2),
        shared_model::fixtures::node("caller", NodeKind::Function, "caller", "caller", "src/c.ts", shared_model::Language::Rust, 3),
    ];
    let edges = [site("caller", "a", EdgeKind::Calls, 5), site("caller", "b", EdgeKind::Calls, 6)];
    let project = graph_project("neighbour-multi-sites", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"target"}));
    assert!(text.contains("- caller (function) - src/c.ts:5"), "{text}");
    assert!(text.contains("- caller (function) - src/c.ts:6"), "{text}");
}
