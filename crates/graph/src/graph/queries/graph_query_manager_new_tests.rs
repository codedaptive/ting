// codechi:test zit
//! `GraphQueryManager::new` reads through the reader it is given.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

#[test]
fn a_manager_reads_its_reader() {
    let g = graph_fixture();
    assert_eq!(
        GraphQueryManager::new(&g)
            .get_exported_symbols("src/main.ts")
            .len(),
        1
    );
}
