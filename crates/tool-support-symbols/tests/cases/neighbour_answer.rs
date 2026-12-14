use serde_json::{json, Value};

use shared::{EdgeKind, Node, NodeKind};
use graph_reader::contracts::rows as row;
use project_fake::FakeProject;
use tool_protocol::ProjectHandle;

fn graph_project(label: &str, nodes: &[Node], edges: &[shared::Edge]) -> FakeProject {
    let paths: std::collections::BTreeSet<_> = nodes.iter().map(|n| n.file_path.as_str()).collect();
    let files: Vec<_> = paths.into_iter().map(|path| {
        shared::FileRecord {
            content_hash: source_model::hash_content(""),
            node_count: nodes.iter().filter(|node| node.file_path == path).count() as u32,
            ..row::file(path, shared::Language::Rust)
        }
    }).collect();
    let rows = graph_api::StoreBatch { nodes, edges, files: &files, ..Default::default() };
    let mut project = FakeProject::with_rows(format!("/{label}"), &rows).unwrap();
    for file in files {
        project.sources.insert(project.root.join(file.path), "", 1);
    }
    project
}

use tool_support_symbols::neighbour_answer::neighbour_answer;
use tool_support_symbols::NeighbourSide;

fn answer(project: &FakeProject, side: NeighbourSide, args: Value) -> String {
    let Value::Object(map) = args else { panic!("not an object") };
    let result = neighbour_answer(project, &map, side);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

/// `run` is called by `main` and `serve` (through an import) and calls `helper` and `Shape::new`.
fn project(label: &str) -> FakeProject {
    let nodes = [
        row::node("run", NodeKind::Function, "run", "run", "src/cli.rs", shared::Language::Rust, 10),
        row::node("main", NodeKind::Function, "main", "main", "src/main.rs", shared::Language::Rust, 3),
        row::node("serve", NodeKind::Function, "serve", "serve", "src/serve.rs", shared::Language::Rust, 7),
        row::node("helper", NodeKind::Function, "helper", "helper", "src/cli.rs", shared::Language::Rust, 30),
        row::node("new", NodeKind::Method, "new", "new", "src/shape.rs", shared::Language::Rust, 2),
    ];
    let edges = [
        row::edge("main", "run", EdgeKind::Calls, None),
        row::edge("serve", "run", EdgeKind::Imports, None),
        row::edge("run", "helper", EdgeKind::Calls, None),
        row::edge("run", "new", EdgeKind::Instantiates, None),
    ];
    graph_project(label, &nodes, &edges)
}

#[test]
fn one_definition_is_the_flat_list_with_labels() {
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
fn the_limit_cut_is_said() {
    let project = project("neighbours-limit");
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol": "run", "limit": 1}));
    assert_eq!(
        text,
        "**Callers of run (1 found)**\n\n- main (function) - src/main.rs:3\n\n> Showing 1 of 2 callers; pass `limit` (up to 100) to widen.\n\nMay be missing edges: cut short by the limit of 1\nIndex: no revision write 1"
    );
}

#[test]
fn none_found_and_not_found_answers() {
    let project = project("neighbours-none");
    let none = answer(&project, NeighbourSide::Callers, json!({"symbol": "main"}));
    assert_eq!(none, "No callers found in the index for \"main\"\n\nComplete.\nIndex: no revision write 1");
    let missing = answer(&project, NeighbourSide::Callees, json!({"symbol": "zzzqqq"}));
    assert_eq!(missing, "No symbol \"zzzqqq\" found in the index\n\nIndex: no revision write 1");
}

#[test]
fn several_definitions_get_a_section_each_and_file_narrows() {
    let nodes = [
        Node {
            qualified_name: "Outbox::insert".into(),
            ..row::node("o", NodeKind::Method, "insert", "insert", "src/outbox.rs", shared::Language::Rust, 44)
        },
        Node { qualified_name: "Fed::insert".into(), ..row::node("f", NodeKind::Method, "insert", "insert", "src/fed.rs", shared::Language::Rust, 31) },
        row::node("append", NodeKind::Method, "append", "append", "src/outbox.rs", shared::Language::Rust, 76),
    ];
    let edges = [row::edge("append", "o", EdgeKind::Calls, None)];
    let project = graph_project("neighbours-groups", &nodes, &edges);
    let text = answer(&project, NeighbourSide::Callers, json!({"symbol": "insert"}));
    assert_eq!(
        text,
        "**Callers of insert — 2 distinct definitions (narrow with `file`)**\n\n\
         **Fed::insert** (method) — src/fed.rs:31\n- (no callers found in the index)\n\n\
         **Outbox::insert** (method) — src/outbox.rs:44\n- append (method) - src/outbox.rs:76\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    );
    let narrowed = answer(&project, NeighbourSide::Callers, json!({"symbol": "insert", "file": "outbox.rs"}));
    assert_eq!(
        narrowed,
        "**Callers of insert (1 found)**\n\n- append (method) - src/outbox.rs:76\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    );
    let unmatched = answer(&project, NeighbourSide::Callers, json!({"symbol": "insert", "file": "nope.rs"}));
    assert!(unmatched.ends_with(
        "\n\n> **Note:** no definition of \"insert\" matches file \"nope.rs\" — showing all definitions instead.\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    ));
}

#[path = "neighbour_answer_sites.rs"]
mod sites;
