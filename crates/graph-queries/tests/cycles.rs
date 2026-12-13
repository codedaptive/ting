#[path = "../../graph/tests/support/rows.rs"]
mod support;

use graph_queries::find_file_cycles;

fn pairs(edges: &[(&str, &str)]) -> Vec<(String, String)> {
    edges.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect()
}

#[test]
fn no_loop_including_diamond_and_empty_graph() {
    assert_eq!(find_file_cycles(&pairs(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")])), Vec::<Vec<String>>::new());
    assert_eq!(find_file_cycles(&[]), Vec::<Vec<String>>::new());
    assert_eq!(find_file_cycles(&pairs(&[("a", "a")])), Vec::<Vec<String>>::new());
}

#[test]
fn overlapping_loops_form_one_knot() {
    assert_eq!(find_file_cycles(&pairs(&[("a", "b"), ("b", "a"), ("a", "c"), ("c", "b")])), vec![vec!["a", "b", "c"]]);
    assert_eq!(find_file_cycles(&pairs(&[("a", "b"), ("b", "a"), ("a", "c"), ("c", "a")])), vec![vec!["a", "b", "c"]]);
}

#[test]
fn separate_knots_smallest_first_exclude_connectors() {
    assert_eq!(
        find_file_cycles(&pairs(&[("p", "q"), ("q", "r"), ("r", "p"), ("q", "x"), ("x", "a"), ("a", "b"), ("b", "a")])),
        vec![vec!["a", "b"], vec!["p", "q", "r"]]
    );
}

#[test]
fn equal_size_groups_use_locale_order() {
    assert_eq!(
        find_file_cycles(&pairs(&[("B", "Z"), ("Z", "B"), ("a", "b"), ("b", "a")])),
        vec![vec!["a", "b"], vec!["B", "Z"]]
    );
}

use ::shared::{EdgeKind, Language, NodeKind};
use graph_queries::GraphQueryManager;
use graph_reader::InMemoryGraph;
use support::{edge, file, node};

#[test]
fn calls_loop_is_not_an_import_cycle() {
    let ts = Language::Typescript;
    let f = |id: &str, path: &str| node(id, NodeKind::Function, id, id, path, ts, 1);
    let graph = InMemoryGraph::new(
        vec![f("a", "a.ts"), f("b", "b.ts")],
        vec![edge("a", "b", EdgeKind::Calls, None), edge("b", "a", EdgeKind::Calls, None)],
        vec![file("a.ts", ts), file("b.ts", ts)],
    );
    assert_eq!(GraphQueryManager::new(&graph).find_circular_dependencies(), Vec::<Vec<String>>::new());
}

#[test]
fn import_cycle_excludes_incoming_file() {
    let ts = Language::Typescript;
    let f = |id: &str, path: &str| node(id, NodeKind::Function, id, id, path, ts, 1);
    let graph = InMemoryGraph::new(
        vec![f("a", "a.ts"), f("b", "b.ts"), f("c", "c.ts")],
        vec![
            edge("a", "b", EdgeKind::Imports, None),
            edge("b", "a", EdgeKind::Imports, None),
            edge("c", "a", EdgeKind::Imports, None),
        ],
        vec![file("a.ts", ts), file("b.ts", ts), file("c.ts", ts)],
    );
    assert_eq!(GraphQueryManager::new(&graph).find_circular_dependencies(), vec![vec!["a.ts", "b.ts"]]);
}
