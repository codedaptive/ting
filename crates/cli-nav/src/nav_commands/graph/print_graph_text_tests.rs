// codechi:test rit
//! The fork's text answers at 4fdda779: callers/callees `codegraph.ts:2692-2721`, impact `2823-2850`, but for the empty lines naming the index (rule 47). `console.log` adds the
//! newline after each line; `warn` and `info` print on stdout.

use super::{print_graph_text, CollectedDefinition, GraphAnswer};
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS as G};

#[test]
fn color_callers_paints_header_description_relationships_and_limit() {
    let g = Glyphs { colors: ANSI_COLORS, ..G };
    let answer = GraphAnswer { command: "callers", symbol: "t", file: None, filtered_out: false, note: None, collected: vec![callers_of_t()], union: CollectedDefinition::default(), number: 1.0 };
    let mut out = Vec::new();
    print_graph_text(&answer, &g, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "\x1b[1m\nCallers of \"t\" (1 of 2):\n\x1b[0m\n\x1b[2mfunction t (typescript) — t.ts:1\x1b[0m\n\x1b[36mmethod      \x1b[0m\x1b[37ma\x1b[0m\x1b[2m\x1b[0m\n\x1b[2m  a.ts:2\x1b[0m\n\n\x1b[2mShowing 1 of 2 callers; pass --limit 2 to show all.\x1b[0m\n");
}

use ::shared::{Edge, Node};
use serde_json::json;

pub(super) fn node(id: &str, kind: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": kind, "name": id, "qualifiedName": "", "filePath": path,
        "language": "typescript", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

fn edge(source: &str, target: &str, kind: &str) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": kind})).unwrap()
}

pub(super) fn entry(group: Vec<Node>, nodes: Vec<Node>, edges: Vec<Edge>) -> CollectedDefinition {
    CollectedDefinition { group, nodes, edges, ..CollectedDefinition::default() }
}

fn print(command: &str, collected: Vec<CollectedDefinition>, number: f64, note: Option<&str>) -> String {
    let answer = GraphAnswer {
        command, symbol: "t", file: None, filtered_out: note.is_some(), note: note.map(String::from),
        collected, union: CollectedDefinition::default(), number,
    };
    let mut out = Vec::new();
    print_graph_text(&answer, &G, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn callers_of_t() -> CollectedDefinition {
    entry(
        vec![node("t", "function", "t.ts", 1)],
        vec![node("a", "method", "a.ts", 2), node("F", "file", "f.ts", 0)],
        vec![edge("a", "t", "calls"), edge("F", "t", "imports"), edge("F", "t", "references")],
    )
}

#[test]
fn one_definition_heads_its_list_and_kinds_other_than_calls_are_bracketed() {
    assert_eq!(
        print("callers", vec![callers_of_t()], 20.0, None),
        "\nCallers of \"t\" (2):\n\nfunction t (typescript) — t.ts:1\n\
         method      a\n  a.ts:2\n\n\
         file        F [imports, references]\n  f.ts\n\n"
    );
}

#[test]
fn a_cut_list_counts_shown_of_total_and_ends_with_the_hint() {
    assert_eq!(
        print("callees", vec![callers_of_t()], 1.0, None),
        "\nCallees of \"t\" (1 of 2):\n\nfunction t (typescript) — t.ts:1\nmethod      a\n  a.ts:2\n\nShowing 1 of 2 callees; pass --limit 2 to show all.\n"
    );
    assert_eq!(print("callers", vec![callers_of_t()], f64::NAN, None), "\nCallers of \"t\" (2):\n\nfunction t (typescript) — t.ts:1\n");
    let none = entry(vec![node("t", "function", "t.ts", 1)], vec![], vec![]);
    assert_eq!(
        print("callers", vec![none], -1.0, None),
        format!("\nCallers of \"t\" (0 of 0):\n\nfunction t (typescript) — t.ts:1\n{} No callers found in the index for \"t\"\n", G.info)
    );
}

#[test]
fn rit_callers_show_capped_own_sites_and_recursion_before_relationships() {
    let target = node("t", "function", "t.ts", 1);
    let mut edges: Vec<Edge> = (1..=12).map(|line| serde_json::from_value(json!({"source":"t", "target":"t", "kind":"calls", "line":line})).unwrap()).collect();
    edges.push(edge("t", "t", "references"));
    let mut recursive = entry(vec![target.clone()], vec![target], edges);
    recursive.recursive.insert("t".into());
    assert_eq!(print("callers", vec![recursive], 20.0, None), "\nCallers of \"t\" (1):\n\nfunction t (typescript) — t.ts:1\nfunction    t (calls itself) [references]\n  t.ts:1, 2, 3, 4, 5, 6, 7, 8, 9, 10, +2 more\n\n");
}

#[test]
fn callees_show_declaration_even_when_edges_have_sites() {
    let edges = vec![serde_json::from_value(json!({"source":"t", "target":"a", "kind":"calls", "line":9})).unwrap()];
    let entry = entry(vec![node("t", "function", "t.ts", 1)], vec![node("a", "function", "a.ts", 4)], edges);
    assert_eq!(print("callees", vec![entry], 20.0, None), "\nCallees of \"t\" (1):\n\nfunction t (typescript) — t.ts:1\nfunction    a\n  a.ts:4\n\n");
}

#[test]
fn no_results_for_one_definition_is_an_info_line() {
    // Both say where they looked (SPEC-ting-server rule 47).
    let rows = [
        ("callees", "\nCallees of \"t\" (0):\n\nfunction t (typescript) — t.ts:1\nℹ No callees found in the index for \"t\"\n"),
        ("callers", "\nCallers of \"t\" (0):\n\nfunction t (typescript) — t.ts:1\nℹ No callers found in the index for \"t\"\n"),
    ];
    for (command, want) in rows {
        let lonely = entry(vec![node("t", "function", "t.ts", 1)], vec![], vec![]);
        assert_eq!(print(command, vec![lonely], 20.0, None), want, "{command}");
    }
}

#[test]
fn several_definitions_get_one_header_and_a_heading_each() {
    let lonely = entry(vec![node("t", "function", "u.ts", 7)], vec![], vec![]);
    let note = "no definition of \"t\" matches file \"x\" — showing all definitions instead.";
    assert_eq!(
        print("callers", vec![callers_of_t(), lonely], 1.0, Some(note)),
        format!(
            "{} {note}\n\
             \nCallers of \"t\" — 2 distinct definitions (narrow with --file):\n\
             \nfunction t (typescript) — t.ts:1 (1 of 2):\n\nmethod      a\n  a.ts:2\n\nShowing 1 of 2 callers; pass --limit 2 to show all.\n\
             \nfunction t (typescript) — u.ts:7 (0):\n\n  (no callers found in the index)\n",
            G.warn
        )
    );
}

#[test]
fn impact_with_several_definitions_heads_each_radius() {
    let one = entry(vec![node("t", "function", "t.ts", 1)], vec![node("t", "function", "t.ts", 1)], vec![]);
    let two = entry(vec![node("t", "function", "u.ts", 4)], vec![node("t", "function", "u.ts", 4)], vec![]);
    assert_eq!(
        print("impact", vec![one, two], 2.0, None),
        "\nImpact of changing \"t\" — 2 distinct definitions (each with its own blast radius; narrow with --file):\n\
         \nfunction t (typescript) — t.ts:1 — 1 affected symbols:\n\nt.ts\n  function    t:1\n\n\
         \nfunction t (typescript) — u.ts:4 — 1 affected symbols:\n\nu.ts\n  function    t:4\n\n"
    );
}
