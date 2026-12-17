// codechi:test zit
//! `get_file_dependents`: graph.test.ts "File dependency analysis", the dependent half.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

#[test]
fn reports_cross_file_dependents_through_the_symbol_graph() {
    let g = graph_fixture();
    assert!(GraphQueryManager::new(&g)
        .get_file_dependents("src/utils.ts")
        .contains(&"src/main.ts".into()));
}

#[test]
fn counts_extends_and_implements_as_dependents() {
    let g = graph_fixture();
    assert!(GraphQueryManager::new(&g)
        .get_file_dependents("src/base.ts")
        .contains(&"src/derived.ts".into()));
}

#[test]
fn never_lists_a_file_as_its_own_dependent() {
    let g = graph_fixture();
    let q = GraphQueryManager::new(&g);
    for f in [
        "src/main.ts",
        "src/utils.ts",
        "src/base.ts",
        "src/derived.ts",
    ] {
        assert!(!q.get_file_dependents(f).contains(&f.to_string()));
    }
}
