// codechi:test zit
use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn hides_the_rows_of_path_hidden_and_replaced_nodes() {
    let shadow = shadow();
    assert!(shadow.hides_node_row("gone"));
    assert!(shadow.hides_node_row("moved"));
    assert!(!shadow.hides_node_row("x"));
}
