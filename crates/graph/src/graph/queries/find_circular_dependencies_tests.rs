// codechi:test zit
//! `find_circular_dependencies`: only file import cycles count.

use crate::graph::queries::GraphQueryManager;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::{edge, file, graph_fixture, node};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn zut_fixture_has_no_cycles() {
    let graph = graph_fixture();
    assert_eq!(
        GraphQueryManager::new(&graph).find_circular_dependencies(),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn zut_calls_loop_is_not_an_import_cycle() {
    let ts = Language::Typescript;
    let f = |id: &str, path: &str| node(id, NodeKind::Function, id, id, path, ts, 1);
    let graph = InMemoryGraph::new(
        vec![f("a", "a.ts"), f("b", "b.ts")],
        vec![
            edge("a", "b", EdgeKind::Calls, None),
            edge("b", "a", EdgeKind::Calls, None),
        ],
        vec![file("a.ts", ts), file("b.ts", ts)],
    );
    assert_eq!(
        GraphQueryManager::new(&graph).find_circular_dependencies(),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn zut_import_cycle_excludes_incoming_file() {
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
    assert_eq!(
        GraphQueryManager::new(&graph).find_circular_dependencies(),
        vec![vec!["a.ts", "b.ts"]]
    );
}

#[test]
fn zut_interface_call_to_test_fake_is_not_an_import_cycle() {
    let ts = Language::Typescript;
    let f = |id: &str, path: &str| node(id, NodeKind::Function, id, id, path, ts, 1);
    let graph = InMemoryGraph::new(
        vec![f("pool", "pool.ts"), f("fake", "pool.test.ts")],
        vec![
            edge("pool", "fake", EdgeKind::Calls, None),
            edge("fake", "pool", EdgeKind::Imports, None),
        ],
        vec![file("pool.ts", ts), file("pool.test.ts", ts)],
    );
    assert_eq!(
        GraphQueryManager::new(&graph).find_circular_dependencies(),
        Vec::<Vec<String>>::new()
    );
}
