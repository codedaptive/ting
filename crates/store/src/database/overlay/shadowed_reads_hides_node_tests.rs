// codechi:test zit
use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn hides_only_nodes_at_shadowed_paths() {
    let shadow = shadow();
    assert!(shadow.hides_node("gone"));
    assert!(!shadow.hides_node("moved"));
    assert!(!shadow.hides_node("x"));
}
