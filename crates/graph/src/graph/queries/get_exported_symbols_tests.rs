// codechi:test zit
//! `get_exported_symbols`: only nodes marked exported, in file order.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

#[test]
fn lists_the_exported_symbols_of_a_file() {
    let g = graph_fixture();
    let ids: Vec<String> = GraphQueryManager::new(&g)
        .get_exported_symbols("src/utils.ts")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, ["fn:formatValue", "fn:processValue", "fn:doubleValue"]);
}
