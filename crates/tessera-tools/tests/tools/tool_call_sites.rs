//! Call-site navigation through the registered tools over an indexed Rust repository.

use serde_json::json;
use ::shared_model::EdgeKind;
use ::graph_reader::GraphReader;

use crate::indexed_repo::IndexedRepo;

const MATH: &str = "fn factorial(n: u64) -> u64 {\n    if n <= 1 { 1 } else { n * factorial(n - 1) }\n}\nfn tally() {\n    factorial(3);\n    factorial(4);\n}\n";

/// The repository every test here reads, indexed once.
fn repo() -> &'static IndexedRepo {
    let calls = "    target();\n".repeat(30);
    let lib = format!("fn target() {{}}\nfn build() {{\n    target();\n    target();\n}}\nfn busy() {{\n{calls}}}\n");
    IndexedRepo::shared("call-sites", &[("src/lib.rs", &lib), ("src/math.rs", MATH)])
}

fn rit_indexed_graph_keeps_recursive_and_multiple_call_sites() {
    let repo = repo();
    let project = repo.project();
    let graph = project.graph();
    let factorial = &graph.nodes_by_name("factorial")[0];
    let build = &graph.nodes_by_name("build")[0];
    let target = &graph.nodes_by_name("target")[0];
    let self_lines: Vec<_> = graph.outgoing_edges(&factorial.id, &[EdgeKind::Calls]).into_iter()
        .filter(|e| e.target == factorial.id).map(|e| e.line).collect();
    assert_eq!(self_lines, [Some(2)], "factorial self edge");
    let build_lines: Vec<_> = graph.outgoing_edges(&build.id, &[EdgeKind::Calls]).into_iter()
        .filter(|e| e.target == target.id).map(|e| e.line).collect();
    assert_eq!(build_lines, [Some(3), Some(4)], "build call edges");
}

fn sites(tool: &str, symbol: &str, expected: &[&str], unique: Option<&str>) {
    let text = repo().text(tool, json!({"symbol":symbol}));
    for line in expected {
        assert!(text.contains(line), "{text}");
    }
    if let Some(caller) = unique {
        assert_eq!(text.matches(caller).count(), 1, "{text}");
    }
}

fn rit_node_trail_shows_callers_at_sites_with_a_three_site_cap() {
    let repo = repo();
    let text = repo.text("node", json!({"symbol":"target"}));
    let called_by = text.lines().find(|line| line.starts_with("**Called by ←**")).unwrap_or("");
    assert!(called_by.contains("build (src/lib.rs:3, 4)"), "{text}");
    assert!(called_by.contains("busy (src/lib.rs:7, 8, 9, +27 more)"), "{text}");
}

fn rit_node_trail_includes_recursive_caller_but_not_recursive_callee() {
    let repo = repo();
    let text = repo.text("node", json!({"symbol":"factorial"}));
    let called_by = text.lines().find(|line| line.starts_with("**Called by ←**")).unwrap_or("");
    assert!(called_by.contains("factorial (src/math.rs:2, calls itself)"), "{text}");
    assert!(called_by.contains("tally (src/math.rs:5, 6)"), "{text}");
    let calls = text.lines().find(|line| line.starts_with("**Calls →**")).unwrap_or("");
    assert!(!calls.contains("factorial"), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, sites;
        rit_callers_show_both_call_sites: ("callers", "target", &["- build (function) - src/lib.rs:3, 4"], Some("- build (function)")),
        rit_callers_cap_busy_sites_at_ten: ("callers", "target", &["- busy (function) - src/lib.rs:7, 8, 9, 10, 11, 12, 13, 14, 15, 16, +20 more"], None),
        rit_callers_include_the_recursive_call_and_two_tally_sites: ("callers", "factorial", &["- factorial (function) - src/math.rs:2 — calls itself", "- tally (function) - src/math.rs:5, 6"], None),
        rit_callees_include_recursion_at_the_declaration: ("callees", "factorial", &["- factorial (function) - src/math.rs:1 — calls itself"], None),
    );
    scenarios!(cases;
        rit_indexed_graph_keeps_recursive_and_multiple_call_sites,
        rit_node_trail_shows_callers_at_sites_with_a_three_site_cap,
        rit_node_trail_includes_recursive_caller_but_not_recursive_callee,
    );
}
