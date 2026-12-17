// codechi:test rit
use serde_json::{json, Map};

use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::shared::Provenance;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::format_trail;

#[test]
fn rit_callees_and_callers_are_named_with_their_places() {
    // The shape of golden node/dispatch-in-file.txt's trail.
    let mut nodes = vec![
        symbol("d", NodeKind::Function, "dispatch", "src/mod.rs", 31),
        symbol("m", NodeKind::Function, "main", "src/main.rs", 15),
    ];
    let mut edges = vec![
        edge("m", "d", EdgeKind::Calls),
        edge("d", "d", EdgeKind::Calls),
    ];
    for i in 0..13 {
        let id = format!("r{i:02}");
        nodes.push(symbol(
            &id,
            NodeKind::Function,
            "run",
            &format!("src/c{i:02}.rs"),
            3,
        ));
        edges.push(edge("d", &id, EdgeKind::Calls));
    }
    let project = graph_project("trail", &nodes, &edges);
    let text = format_trail(&project.open(), &nodes[0]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[..2],
        [
            "",
            "**Trail — node any of these to follow it (no Read needed)**"
        ]
    );
    assert!(
        lines[2].starts_with("**Calls →** run (src/c00.rs:3), run (src/c01.rs:3), "),
        "{text}"
    );
    assert!(lines[2].ends_with("run (src/c11.rs:3), +1 more"), "{text}");
    assert_eq!(
        lines[3],
        "**Called by ←** dispatch (src/mod.rs:31, calls itself), main (src/main.rs:15)"
    );
}

#[test]
fn rit_caller_shows_both_call_site_lines_once() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("build", NodeKind::Method, "build", "src/report.ts", 8),
    ];
    let mut first = edge("build", "log", EdgeKind::Calls);
    first.line = Some(9);
    let mut second = edge("build", "log", EdgeKind::Calls);
    second.line = Some(10);
    let project = graph_project("trail-sites", &nodes, &[first, second]);
    let text = format_trail(&project.open(), &nodes[0]);
    assert_eq!(text.lines().last().unwrap(), "**Called by ←** build (src/report.ts:9, 10)");
}

#[test]
fn rit_busy_caller_shows_three_sites_and_the_remainder() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("busy", NodeKind::Function, "busy", "src/busy.ts", 3),
    ];
    let edges: Vec<_> = (4..=33)
        .map(|line| {
            let mut call = edge("busy", "log", EdgeKind::Calls);
            call.line = Some(line);
            call
        })
        .collect();
    let project = graph_project("trail-busy", &nodes, &edges);
    let text = format_trail(&project.open(), &nodes[0]);
    assert_eq!(text.lines().last().unwrap(), "**Called by ←** busy (src/busy.ts:4, 5, 6, +27 more)");
}

#[test]
fn rit_caller_without_a_site_falls_back_to_its_declaration() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("build", NodeKind::Method, "build", "src/report.ts", 8),
    ];
    let project = graph_project("trail-no-site", &nodes, &[edge("build", "log", EdgeKind::Calls)]);
    let text = format_trail(&project.open(), &nodes[0]);
    assert_eq!(text.lines().last().unwrap(), "**Called by ←** build (src/report.ts:8)");
}

#[test]
fn rit_recursion_is_a_caller_once_and_never_a_callee() {
    let nodes = [
        symbol("factorial", NodeKind::Function, "factorial", "src/math.ts", 1),
        symbol("tally", NodeKind::Function, "tally", "src/math.ts", 5),
        symbol("multiply", NodeKind::Function, "multiply", "src/math.ts", 10),
    ];
    let mut recursive = edge("factorial", "factorial", EdgeKind::Calls);
    recursive.line = Some(2);
    let mut tally = edge("tally", "factorial", EdgeKind::Calls);
    tally.line = Some(6);
    let project = graph_project(
        "trail-recursive",
        &nodes,
        &[recursive, tally, edge("factorial", "multiply", EdgeKind::Calls)],
    );
    let text = format_trail(&project.open(), &nodes[0]);
    let calls = text.lines().find(|line| line.starts_with("**Calls →**")).unwrap();
    assert_eq!(calls, "**Calls →** multiply (src/math.ts:10)");
    let callers = text.lines().find(|line| line.starts_with("**Called by ←**")).unwrap();
    assert_eq!(callers, "**Called by ←** factorial (src/math.ts:2, calls itself), tally (src/math.ts:6)");
}

#[test]
fn rit_caller_trail_caps_neighbours_at_twelve() {
    let mut nodes = vec![symbol("target", NodeKind::Function, "target", "src/target.ts", 1)];
    let mut edges = Vec::new();
    for i in 0..13 {
        let id = format!("caller{i:02}");
        nodes.push(symbol(&id, NodeKind::Function, &id, "src/callers.ts", 1));
        let mut call = edge(&id, "target", EdgeKind::Calls);
        call.line = Some(5);
        edges.push(call);
    }
    let project = graph_project("trail-caller-cap", &nodes, &edges);
    let text = format_trail(&project.open(), &nodes[0]);
    let callers = text.lines().last().unwrap();
    assert!(callers.starts_with("**Called by ←** caller00 (src/callers.ts:5), "), "{text}");
    assert!(callers.ends_with("caller11 (src/callers.ts:5), +1 more"), "{text}");
    assert!(!callers.contains("caller12"), "{text}");
}

#[test]
fn rit_a_synthesized_hop_reads_as_dynamic_and_no_neighbours_is_no_trail() {
    let nodes = [
        symbol("a", NodeKind::Function, "emit", "src/a.rs", 3),
        symbol("b", NodeKind::Function, "onUpdate", "src/b.rs", 9),
    ];
    let mut metadata = Map::new();
    metadata.insert("synthesizedBy".into(), json!("callback"));
    metadata.insert("registeredAt".into(), json!("src/app.rs:12"));
    let mut hop = edge("a", "b", EdgeKind::Calls);
    hop.metadata = Some(metadata);
    hop.provenance = Some(Provenance::Heuristic);
    let project = graph_project("trail-dynamic", &nodes, &[hop]);
    let text = format_trail(&project.open(), &nodes[0]);
    let calls = text.lines().nth(2).unwrap();
    assert!(
        calls.starts_with("**Calls →** onUpdate (src/b.rs:9) [dynamic: "),
        "{text}"
    );
    assert!(calls.ends_with(" @src/app.rs:12]"), "{text}");
    let lone = graph_project("trail-none", &nodes, &[]);
    assert_eq!(format_trail(&lone.open(), &nodes[0]), "");
}
