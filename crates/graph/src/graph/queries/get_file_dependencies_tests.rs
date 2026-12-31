// codechi:test zit
//! `get_file_dependencies`: graph.test.ts "File dependency analysis", the dependency half.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

#[test]
fn reports_cross_file_dependencies_through_the_symbol_graph() {
    let g = graph_fixture();
    let deps = GraphQueryManager::new(&g).get_file_dependencies("src/main.ts");
    assert!(deps.contains(&"src/utils.ts".into()) && deps.contains(&"src/derived.ts".into()));
}

#[test]
fn counts_extends_and_implements_as_dependencies() {
    let g = graph_fixture();
    let deps = GraphQueryManager::new(&g).get_file_dependencies("src/derived.ts");
    assert!(deps.contains(&"src/base.ts".into()));
}

#[test]
fn never_lists_a_file_as_its_own_dependency() {
    let g = graph_fixture();
    let q = GraphQueryManager::new(&g);
    for f in [
        "src/main.ts",
        "src/utils.ts",
        "src/base.ts",
        "src/derived.ts",
    ] {
        assert!(!q.get_file_dependencies(f).contains(&f.to_string()));
    }
}
