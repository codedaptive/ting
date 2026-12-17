// codechi:test zit
use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn replaces_only_the_replaced_base_nodes() {
    let shadow = shadow();
    assert!(shadow.replaces_node("moved"));
    assert!(!shadow.replaces_node("gone"));
    assert!(!shadow.replaces_node("x"));
}
