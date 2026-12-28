// codechi:test rit
use serde_json::{json, Map, Value};

use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use crate::handlers::test_graph::edge;
use crate::handlers::test_graph::graph_project;
use crate::handlers::test_graph::symbol;
use crate::project::test_project::TestProject;

use super::neighbour_answer::neighbour_answer;
use super::neighbour_side::NeighbourSide;

fn answer(project: &TestProject, side: NeighbourSide, args: Value) -> String {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    let result = neighbour_answer(&project.open(), &map, side);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

/// `run` is called by `main` and `serve` (through an import) and calls `helper` and `Shape::new`.
fn project(label: &str) -> TestProject {
    let nodes = [
        symbol("run", NodeKind::Function, "run", "src/cli.rs", 10),
        symbol("main", NodeKind::Function, "main", "src/main.rs", 3),
        symbol("serve", NodeKind::Function, "serve", "src/serve.rs", 7),
        symbol("helper", NodeKind::Function, "helper", "src/cli.rs", 30),
        symbol("new", NodeKind::Method, "new", "src/shape.rs", 2),
    ];
    let edges = [
        edge("main", "run", EdgeKind::Calls),
        edge("serve", "run", EdgeKind::Imports),
        edge("run", "helper", EdgeKind::Calls),
        edge("run", "new", EdgeKind::Instantiates),
    ];
    graph_project(label, &nodes, &edges)
}

#[test]
fn rit_one_definition_is_the_flat_list_with_labels() {
    let project = project("neighbours-flat");
    let callers = answer(&project, NeighbourSide::Callers, json!({"symbol": "run"}));
    assert_eq!(
        callers,
        "**Callers of run (2 found)**\n\n- main (function) - src/main.rs:3\n- serve (function) - src/serve.rs:7 — via import\n\nComplete.\nIndex: no revision write 1"
    );
    let callees = answer(&project, NeighbourSide::Callees, json!({"symbol": "run"}));
    assert_eq!(
        callees,
        "**Callees of run (2 found)**\n\n- helper (function) - src/cli.rs:30\n- new (method) - src/shape.rs:2 — via instantiation\n\nIndex: no revision write 1"
    );
}

#[test]
fn rit_the_limit_cut_is_said() {
    let project = project("neighbours-limit");
    let text = answer(
        &project,
        NeighbourSide::Callers,
        json!({"symbol": "run", "limit": 1}),
    );
    assert_eq!(
        text,
        "**Callers of run (1 found)**\n\n- main (function) - src/main.rs:3\n\n> Showing 1 of 2 callers; pass limit: 2 to show all.\n\nMay be missing edges: cut short by the limit of 1\nIndex: no revision write 1"
    );
}

macro_rules! outside_focus_cut_rows {
    ($($name:ident: $multiple:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut nodes = vec![
                symbol("a", NodeKind::Function, "target", "src/a.rs", 1),
                symbol("inside", NodeKind::Function, "inside", "src/inside.rs", 2),
                symbol("one", NodeKind::Function, "one", "lib/one.rs", 3),
                symbol("two", NodeKind::Function, "two", "lib/two.rs", 4),
            ];
            if $multiple {
                nodes.push(symbol("b", NodeKind::Function, "target", "src/b.rs", 5));
            }
            let edges = [edge("inside", "a", EdgeKind::Calls), edge("one", "a", EdgeKind::Calls), edge("two", "a", EdgeKind::Calls)];
            let project = graph_project(stringify!($name), &nodes, &edges);
            let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"target", "limit":1, "__cgSessionFocus":["src"]}));
            if $multiple {
                assert!(text.contains("2 distinct definitions"), "{text}");
            }
            assert!(text.contains("## Outside focus (2)"), "{text}");
            assert!(text.contains("- … +1 more; pass limit: 2 to show all."), "{text}");
            assert!(!text.contains("> Showing"), "{text}");
            assert!(text.ends_with("\n\nMay be missing edges: cut short by the limit of 1\nIndex: no revision write 1"), "{text}");
        }
    )+};
}

outside_focus_cut_rows!(
    rit_outside_focus_cut_single_definition: false,
    rit_outside_focus_cut_multiple_definitions: true,
);

#[test]
fn rit_none_found_and_not_found_answers() {
    let project = project("neighbours-none");
    let none = answer(&project, NeighbourSide::Callers, json!({"symbol": "main"}));
    assert_eq!(none, "No callers found in the index for \"main\"\n\nComplete.\nIndex: no revision write 1");
    let missing = answer(
        &project,
        NeighbourSide::Callees,
        json!({"symbol": "zzzqqq"}),
    );
    assert_eq!(missing, "No symbol \"zzzqqq\" found in the index\n\nIndex: no revision write 1");
}

#[test]
fn a_missing_symbol_argument_is_refused() {
    let project = project("neighbours-refused");
    let result = neighbour_answer(&project.open(), &Map::new(), NeighbourSide::Callers);
    assert!(result.is_error);
    assert_eq!(
        result.content[0].text,
        "Error: symbol must be a non-empty string"
    );
}

#[test]
fn rit_several_definitions_get_a_section_each_and_file_narrows() {
    let nodes = [
        Node {
            qualified_name: "Outbox::insert".into(),
            ..symbol("o", NodeKind::Method, "insert", "src/outbox.rs", 44)
        },
        Node {
            qualified_name: "Fed::insert".into(),
            ..symbol("f", NodeKind::Method, "insert", "src/fed.rs", 31)
        },
        symbol("append", NodeKind::Method, "append", "src/outbox.rs", 76),
    ];
    let edges = [edge("append", "o", EdgeKind::Calls)];
    let project = graph_project("neighbours-groups", &nodes, &edges);
    let text = answer(
        &project,
        NeighbourSide::Callers,
        json!({"symbol": "insert"}),
    );
    assert_eq!(
        text,
        "**Callers of insert — 2 distinct definitions (narrow with `file`)**\n\n\
         **Fed::insert** (method) — src/fed.rs:31\n- (no callers found in the index)\n\n\
         **Outbox::insert** (method) — src/outbox.rs:44\n- append (method) - src/outbox.rs:76\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    );
    let narrowed = answer(
        &project,
        NeighbourSide::Callers,
        json!({"symbol": "insert", "file": "outbox.rs"}),
    );
    assert_eq!(
        narrowed,
        "**Callers of insert (1 found)**\n\n- append (method) - src/outbox.rs:76\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    );
    let unmatched = answer(
        &project,
        NeighbourSide::Callers,
        json!({"symbol": "insert", "file": "nope.rs"}),
    );
    assert!(unmatched.ends_with(
        "\n\n> **Note:** no definition of \"insert\" matches file \"nope.rs\" — showing all definitions instead.\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    ));
}

fn site(source: &str, target: &str, kind: EdgeKind, line: u32) -> ::shared::Edge {
    let mut e = edge(source, target, kind);
    e.line = Some(line);
    e
}

#[test]
fn rit_neighbour_callers_show_all_sites_once_per_caller() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("build", NodeKind::Method, "build", "src/report.ts", 8),
    ];
    let edges = [site("build", "log", EdgeKind::Calls, 9), site("build", "log", EdgeKind::Calls, 10)];
    let project = graph_project("neighbour-sites", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"log"}));
    assert!(text.contains("- build (method) - src/report.ts:9, 10"), "{text}");
    assert_eq!(text.matches("- build (method)").count(), 1);
}

#[test]
fn rit_neighbour_callers_cap_a_busy_callers_sites_at_ten() {
    let nodes = [
        symbol("log", NodeKind::Function, "log", "src/log.ts", 1),
        symbol("busy", NodeKind::Function, "busy", "src/busy.ts", 3),
    ];
    let edges: Vec<_> = (4..=33).map(|n| site("busy", "log", EdgeKind::Calls, n)).collect();
    let project = graph_project("neighbour-busy", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"log"}));
    assert!(text.contains("- busy (function) - src/busy.ts:4, 5, 6, 7, 8, 9, 10, 11, 12, 13, +20 more"), "{text}");
}

#[test]
fn rit_neighbour_callers_without_site_lines_keep_the_declaration() {
    let nodes = [
        symbol("log", NodeKind::Function, "log", "src/log.ts", 1),
        symbol("build", NodeKind::Function, "build", "src/report.ts", 8),
    ];
    let project = graph_project("neighbour-no-site", &nodes, &[edge("build", "log", EdgeKind::Calls)]);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"log"}));
    assert!(text.contains("- build (function) - src/report.ts:8"), "{text}");
}

#[test]
fn rit_neighbour_recursive_caller_uses_call_site() {
    let nodes = [symbol("f", NodeKind::Function, "factorial", "src/math.ts", 1)];
    let project = graph_project("neighbour-recursive-caller", &nodes, &[site("f", "f", EdgeKind::Calls, 2)]);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"factorial"}));
    assert!(text.contains("- factorial (function) - src/math.ts:2 — calls itself"), "{text}");
}

#[test]
fn rit_neighbour_recursive_callee_uses_declaration() {
    let nodes = [symbol("f", NodeKind::Function, "factorial", "src/math.ts", 1)];
    let project = graph_project("neighbour-recursive-callee", &nodes, &[site("f", "f", EdgeKind::Calls, 2)]);
    let text = answer(&project, NeighbourSide::Callees, json!({"symbol":"factorial"}));
    assert!(text.contains("- factorial (function) - src/math.ts:1 — calls itself"), "{text}");
}

#[test]
fn rit_neighbour_recursive_label_precedes_calls_itself() {
    let nodes = [symbol("f", NodeKind::Function, "factorial", "src/math.ts", 1)];
    let project = graph_project("neighbour-recursive-label", &nodes, &[site("f", "f", EdgeKind::Imports, 2)]);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"factorial"}));
    assert!(text.contains("- factorial (function) - src/math.ts:2 — via import — calls itself"), "{text}");
}

#[test]
fn rit_unlinked_read_failure_is_a_tool_failure() {
    let fixture = graph_project(
        "unlinked-read-failure",
        &[symbol("target", NodeKind::Function, "target", "src/target.rs", 1)],
        &[],
    );
    let project = fixture.open();
    let db = ::store::location::database_path(fixture.root());
    let connection = rusqlite::Connection::open(db).unwrap();
    connection.execute("DROP TABLE unresolved_refs", []).unwrap();
    let args = json!({"symbol": "target"}).as_object().unwrap().clone();

    let result = neighbour_answer(&project, &args, NeighbourSide::Callers);
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(result.content[0].text.starts_with("Error: Tool execution failed:"), "{}", result.content[0].text);
}

#[test]
fn rit_neighbour_multi_definition_sections_show_call_sites() {
    let nodes = [
        symbol("a", NodeKind::Function, "target", "src/a.ts", 1),
        symbol("b", NodeKind::Function, "target", "src/b.ts", 2),
        symbol("caller", NodeKind::Function, "caller", "src/c.ts", 3),
    ];
    let edges = [site("caller", "a", EdgeKind::Calls, 5), site("caller", "b", EdgeKind::Calls, 6)];
    let project = graph_project("neighbour-multi-sites", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"target"}));
    assert!(text.contains("- caller (function) - src/c.ts:5"), "{text}");
    assert!(text.contains("- caller (function) - src/c.ts:6"), "{text}");
}

#[test]
fn rit_neighbour_multi_definition_section_cut_says_how_to_show_all() {
    let nodes = [
        symbol("a", NodeKind::Function, "target", "src/a.ts", 1),
        symbol("b", NodeKind::Function, "target", "src/b.ts", 2),
        symbol("one", NodeKind::Function, "one", "src/one.ts", 3),
        symbol("two", NodeKind::Function, "two", "src/two.ts", 4),
    ];
    let edges = [edge("one", "a", EdgeKind::Calls), edge("two", "a", EdgeKind::Calls)];
    let project = graph_project("neighbour-multi-cut", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"target", "limit":1}));
    assert_eq!(text.matches("\n- … +1 more; pass limit: 2 to show all.").count(), 1, "{text}");
}

#[test]
fn rit_neighbour_multi_definition_section_cut_over_100_points_at_the_cli() {
    let mut nodes = vec![
        symbol("a", NodeKind::Function, "target", "src/a.ts", 1),
        symbol("b", NodeKind::Function, "target", "src/b.ts", 2),
    ];
    let mut edges = Vec::new();
    for n in 0..101 {
        let id = format!("c{n}");
        nodes.push(symbol(&id, NodeKind::Function, &id, &format!("src/{id}.ts"), 3));
        edges.push(edge(&id, "a", EdgeKind::Calls));
    }
    let project = graph_project("neighbour-multi-cut-cli", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol":"target", "limit":1}));
    assert_eq!(
        text.matches("\n- … +100 more; pass limit: 100 for the most (the CLI --limit 101 shows all).").count(),
        1,
        "{text}"
    );
}
