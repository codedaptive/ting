use serde_json::{json, Map};

use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use ::shared_model::Provenance;
use graph_reader::contracts::rows::edge;
use crate::indexed_graph::graph_project;
use ::project_fake::test_graph::symbol;

use ::tool_node_details::format_trail;

fn rit_callees_and_callers_are_named_with_their_places() {
    // The shape of golden node/dispatch-in-file.txt's trail.
    let mut nodes = vec![
        symbol("d", NodeKind::Function, "dispatch", "src/mod.rs", 31),
        symbol("m", NodeKind::Function, "main", "src/main.rs", 15),
    ];
    let mut edges = vec![
        edge("m", "d", EdgeKind::Calls, None),
        edge("d", "d", EdgeKind::Calls, None),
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
        edges.push(edge("d", &id, EdgeKind::Calls, None));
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

mod sites;
use sites::*;

fn rit_caller_trail_caps_neighbours_at_twelve() {
    let mut nodes = vec![symbol("target", NodeKind::Function, "target", "src/target.ts", 1)];
    let mut edges = Vec::new();
    for i in 0..13 {
        let id = format!("caller{i:02}");
        nodes.push(symbol(&id, NodeKind::Function, &id, "src/callers.ts", 1));
        let mut call = edge(&id, "target", EdgeKind::Calls, None);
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

fn rit_a_synthesized_hop_reads_as_dynamic_and_no_neighbours_is_no_trail() {
    let nodes = [
        symbol("a", NodeKind::Function, "emit", "src/a.rs", 3),
        symbol("b", NodeKind::Function, "onUpdate", "src/b.rs", 9),
    ];
    let mut metadata = Map::new();
    metadata.insert("synthesizedBy".into(), json!("callback"));
    metadata.insert("registeredAt".into(), json!("src/app.rs:12"));
    let mut hop = edge("a", "b", EdgeKind::Calls, None);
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

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_callees_and_callers_are_named_with_their_places,
        rit_caller_shows_both_call_site_lines_once,
        rit_busy_caller_shows_three_sites_and_the_remainder,
        rit_caller_without_a_site_falls_back_to_its_declaration,
        rit_recursion_is_a_caller_once_and_never_a_callee,
        rit_caller_trail_caps_neighbours_at_twelve,
        rit_a_synthesized_hop_reads_as_dynamic_and_no_neighbours_is_no_trail,
    );
}
